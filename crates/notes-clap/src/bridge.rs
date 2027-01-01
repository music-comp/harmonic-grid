//! Persistent snapshot channel. Only the reader uses a mutex, outside audio.
use crate::controller::Inspection;
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};

pub struct Published {
    pub sequence: u64,
    pub dropped: u64,
    pub inspection: Inspection,
}
#[derive(Default)]
struct Counters {
    sequence: AtomicU64,
    dropped: AtomicU64,
}
pub struct Publisher {
    queue: Producer<Published>,
    counters: Arc<Counters>,
    sequence: u64,
    dropped: u64,
}
#[derive(Clone)]
pub struct Reader {
    queue: Arc<Mutex<Consumer<Published>>>,
    counters: Arc<Counters>,
}
pub fn channel() -> (Publisher, Reader) {
    let (p, c) = RingBuffer::new(8);
    let counters = Arc::new(Counters::default());
    (
        Publisher {
            queue: p,
            counters: counters.clone(),
            sequence: 0,
            dropped: 0,
        },
        Reader {
            queue: Arc::new(Mutex::new(c)),
            counters,
        },
    )
}
impl Publisher {
    pub fn publish(&mut self, inspection: Inspection) {
        self.sequence = self.sequence.saturating_add(1);
        self.counters
            .sequence
            .store(self.sequence, Ordering::Release);
        let value = Published {
            sequence: self.sequence,
            dropped: self.dropped,
            inspection,
        };
        if self.queue.push(value).is_err() {
            self.dropped = self.dropped.saturating_add(1);
        }
        self.counters.dropped.store(self.dropped, Ordering::Release);
    }
}
impl Reader {
    /// Establish the open watermark. Older queued copies are never current.
    pub fn open(&self) -> u64 {
        self.counters.sequence.load(Ordering::Acquire)
    }
    pub fn dropped(&self) -> u64 {
        self.counters.dropped.load(Ordering::Acquire)
    }
    /// Drain at most the queue capacity, retaining only a fresh observation.
    pub fn latest(&self, watermark: u64) -> Option<Published> {
        let mut queue = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        let mut latest = None;
        for _ in 0..8 {
            let Ok(value) = queue.pop() else {
                break;
            };
            if value.sequence > watermark {
                latest = Some(value);
            }
        }
        latest
    }
}
