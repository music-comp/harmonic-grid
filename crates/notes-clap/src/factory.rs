//! Bounded ownership transfer between processing and a non-realtime worker.
use harmonic_grid_engine::{
    Engine, HarmonyConfig, PreparedSource, SourceConfig, SourceId, default_sources,
};
use music_comp_mt::harmony::DiatonicRelation;
use rtrb::{Consumer, Producer, PushError, RingBuffer};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub const BATCH: usize = 8;
pub const LOW: usize = 32;
pub const CAPACITY: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResetSpec {
    pub seed: u64,
    pub start: usize,
    pub relation: u8,
    pub source_seeds: [u64; 6],
}
pub fn relation(n: u8) -> DiatonicRelation {
    match n {
        1 => DiatonicRelation::Semitone,
        2 => DiatonicRelation::RootFifth,
        _ => DiatonicRelation::OneClassApart,
    }
}
impl Default for ResetSpec {
    fn default() -> Self {
        Self {
            seed: 42,
            start: 1,
            relation: 0,
            source_seeds: default_sources().map(|s| s.seed),
        }
    }
}
impl ResetSpec {
    pub fn valid(self) -> bool {
        self.start < 7 && self.relation < 3
    }
    pub fn prepare(self) -> Option<Box<Engine>> {
        if !self.valid() {
            return None;
        }
        let mut e = Engine::prepare(HarmonyConfig {
            seed: self.seed,
            start: self.start,
            relation: relation(self.relation),
            ..HarmonyConfig::default()
        })
        .ok()?;
        for (i, mut source) in default_sources().into_iter().enumerate() {
            source.seed = self.source_seeds[i];
            e.configure_source(SourceId::new(i).ok()?, source).ok()?;
        }
        Some(Box::new(e))
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Request {
    Batch(ResetSpec),
    Source {
        slot: usize,
        revision: u64,
        config: SourceConfig,
    },
}
pub enum Ready {
    Batch(ResetSpec, [Box<Engine>; BATCH]),
    Failed(Request),
    Source {
        slot: usize,
        revision: u64,
        source: PreparedSource,
    },
}
// Large fixed stack value avoids allocating a box around a returned source on RT.
#[allow(clippy::large_enum_variant)]
pub enum Retired {
    Engine(Box<Engine>),
    Source(PreparedSource),
    Batch([Box<Engine>; BATCH]),
}

pub struct Worker {
    requests: Consumer<Request>,
    ready: Producer<Ready>,
    retired: Consumer<Retired>,
}
impl Worker {
    /// The same bounded work unit is used by deterministic tests and the worker.
    pub fn run_once(&mut self) -> bool {
        let mut did = false;
        for _ in 0..128 {
            match self.retired.pop() {
                Ok(old) => {
                    drop(old);
                    did = true;
                }
                Err(_) => break,
            }
        }
        if self.ready.is_full() {
            return did;
        }
        let Ok(request) = self.requests.pop() else {
            return did;
        };
        let result = match request {
            Request::Batch(spec) => {
                let engines: Option<Vec<_>> = (0..BATCH).map(|_| spec.prepare()).collect();
                engines
                    .and_then(|v| v.try_into().ok())
                    .map(|v| Ready::Batch(spec, v))
            }
            Request::Source {
                slot,
                revision,
                config,
            } => PreparedSource::prepare(config)
                .ok()
                .map(|source| Ready::Source {
                    slot,
                    revision,
                    source,
                }),
        };
        let result = result.unwrap_or(Ready::Failed(request));
        {
            // A full queue can only follow a consumer change. Any returned
            // owner is destroyed here on the worker, never in process.
            if let Err(PushError::Full(value)) = self.ready.push(result) {
                drop(value);
            }
        }
        true
    }
}
pub struct Ports {
    pub requests: Producer<Request>,
    pub ready: Consumer<Ready>,
    pub retired: Producer<Retired>,
}
pub fn channels() -> (Ports, Worker) {
    let (rq, rq_c) = RingBuffer::new(8);
    let (rd, rd_c) = RingBuffer::new(16);
    let (rt, rt_c) = RingBuffer::new(128);
    (
        Ports {
            requests: rq,
            ready: rd_c,
            retired: rt,
        },
        Worker {
            requests: rq_c,
            ready: rd,
            retired: rt_c,
        },
    )
}
pub struct Thread {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}
impl Thread {
    pub fn start(mut worker: Worker) -> std::io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let join = thread::Builder::new()
            .name("harmonic-grid-prepare".into())
            .spawn(move || {
                while !flag.load(Ordering::Acquire) {
                    if !worker.run_once() {
                        thread::sleep(Duration::from_millis(1));
                    }
                }
                while worker.run_once() {}
            })?;
        Ok(Self {
            stop,
            join: Some(join),
        })
    }
}
impl Drop for Thread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}
