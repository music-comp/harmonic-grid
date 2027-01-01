use harmonic_grid_engine::{BlockTime, ClockTick, Engine, HarmonyConfig, schedule_block};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
};

thread_local! {
    static COUNTS: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
}
fn count(allocate: bool) {
    let _ = COUNTS.try_with(|cell| {
        if let Some((a, d)) = cell.get() {
            cell.set(Some((
                a + usize::from(allocate),
                d + usize::from(!allocate),
            )));
        }
    });
}
struct Counting;
// SAFETY: every operation delegates the original pointer and layout to System.
// The thread-local counter does not access or alter the allocation.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(true);
        // SAFETY: the caller supplies a valid allocation layout.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        count(false);
        // SAFETY: the caller supplies the pointer and matching allocation layout.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count(false);
        count(true);
        // SAFETY: the caller supplies the original allocation and a valid new size.
        unsafe { System.realloc(ptr, layout, size) }
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn live_source_edits_and_owned_exchange_preserve_real_machine_streams() {
    use harmonic_grid_engine::*;
    use oxurack_mod_turingmachine::TuringMachine;
    let mut engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    let id = SourceId::new(0).unwrap();
    let other = SourceId::new(1).unwrap();
    let mut config = default_sources()[0];
    config.kind = PulseKind::Turing { stage: 0 };
    engine.configure_source(id, config).unwrap();
    let mut reference = TuringMachine::with_seed(config.seed);
    reference.try_set_physical_length(config.length).unwrap();
    reference.set_inversion_probability(config.q);
    let mut second = TuringMachine::with_seed(default_sources()[1].seed);
    let replacement = SourceConfig {
        seed: 600,
        ..config
    };
    let prepared = PreparedSource::prepare(replacement).unwrap();
    let mut fresh = TuringMachine::with_seed(600);
    fresh.try_set_physical_length(config.length).unwrap();
    fresh.set_inversion_probability(config.q);
    let mut other_config = default_sources()[1];
    other_config.kind = PulseKind::Turing { stage: 2 };
    engine.configure_source(other, other_config).unwrap();
    second.try_set_physical_length(other_config.length).unwrap();
    second.set_inversion_probability(other_config.q);
    COUNTS.with(|c| c.set(Some((0, 0))));
    for i in 0..100 {
        if i == 30 {
            engine
                .set_source_live(id, PulseKind::Turing { stage: 3 }, 8, 0.75)
                .unwrap();
            reference.try_set_physical_length(8).unwrap();
            reference.set_inversion_probability(0.75);
            assert!(
                engine
                    .set_source_live(id, PulseKind::Turing { stage: 7 }, 8, 0.)
                    .is_err()
            );
        }
        let _ = engine.tick_next();
        if i < 50 {
            assert_eq!(engine.source_output(id), Some(&reference.tick()));
        } else {
            assert_eq!(engine.source_output(id), Some(&fresh.tick()));
        }
        assert_eq!(engine.source_output(other), Some(&second.tick()));
        if i == 49 {
            // Keep the displaced owner alive until the allocation guard ends.
            break;
        }
    }
    let old = engine.exchange_source(id, prepared);
    for _ in 0..100 {
        let _ = engine.tick_next();
        assert_eq!(engine.source_output(id), Some(&fresh.tick()));
        assert_eq!(engine.source_output(other), Some(&second.tick()));
    }
    assert_eq!(COUNTS.with(|c| c.replace(None).unwrap()), (0, 0));
    drop(old);
}

#[test]
fn prepared_processing_never_allocates_or_frees() {
    let mut engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    let mut ticks = [ClockTick::default(); 32];
    COUNTS.with(|c| c.set(Some((0, 0))));
    for _ in 0..10_000 {
        black_box(engine.tick_next());
        black_box(engine.snapshot());
        black_box(engine.event(0));
        black_box(schedule_block(
            BlockTime {
                start_quarter: 0.,
                bpm: 120.,
                sample_rate: 48000.,
                frames: 8192,
            },
            &mut ticks,
        ))
        .unwrap();
    }
    let observed = COUNTS.with(|c| c.replace(None).unwrap());
    assert_eq!(observed, (0, 0));
    COUNTS.with(|c| c.set(Some((0, 0))));
    drop(black_box(Vec::<u8>::with_capacity(128)));
    let control = COUNTS.with(|c| c.replace(None).unwrap());
    assert!(control.0 > 0 && control.1 > 0);
}

#[test]
fn voicing_updates_snapshots_and_fanout_are_allocation_free() {
    use harmonic_grid_engine::{
        Destination, Register, SourceId, Voicing, VoicingMode, VoicingTable,
    };
    let mut engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    let table =
        VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default()).unwrap();
    let mut voices = Voicing::new(table, 1).unwrap();
    engine
        .connect(Destination::Articulation, Some(SourceId::new(1).unwrap()))
        .unwrap();
    engine
        .connect(Destination::Voice(0), Some(SourceId::new(2).unwrap()))
        .unwrap();
    COUNTS.with(|c| c.set(Some((0, 0))));
    for _ in 0..2000 {
        voices.consume(&engine.tick_next()).unwrap();
        black_box(voices.snapshot());
    }
    for dest in Destination::ALL {
        engine
            .connect(dest, Some(SourceId::new(0).unwrap()))
            .unwrap();
    }
    for _ in 0..2000 {
        voices.consume(&engine.tick_next()).unwrap();
        black_box(voices.snapshot());
    }
    let observed = COUNTS.with(|c| c.replace(None).unwrap());
    assert_eq!(observed, (0, 0));
}

#[test]
fn renderer_fixed_sink_covers_success_failure_and_cleanup_without_allocations() {
    use harmonic_grid_engine::*;
    struct FixedSink {
        events: [Option<NoteEvent>; 64],
        count: usize,
        reject: bool,
    }
    impl FixedSink {
        fn accept(&mut self, e: NoteEvent) -> Result<(), ()> {
            if self.reject {
                return Err(());
            }
            self.events[self.count % 64] = Some(e);
            self.count += 1;
            Ok(())
        }
    }
    let mut engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    engine
        .connect(Destination::Articulation, Some(SourceId::new(1).unwrap()))
        .unwrap();
    engine
        .connect(Destination::Voice(0), Some(SourceId::new(2).unwrap()))
        .unwrap();
    let table =
        VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default()).unwrap();
    let mut voices = Voicing::new(table, 1).unwrap();
    let mut renderer = NoteRenderer::new(RenderConfig {
        duration: Duration::Millis(40),
        detached_ms: 3,
        strum_ms: 7,
        retrigger: true,
        ..RenderConfig::default()
    })
    .unwrap();
    let mut sink = FixedSink {
        events: [None; 64],
        count: 0,
        reject: false,
    };
    COUNTS.with(|c| c.set(Some((0, 0))));
    let mut transfer = NoteRenderer::default();
    let mut a = voices.snapshot();
    a.current = [64, 60, 67, 72];
    transfer.start(0, &a, &mut |e| sink.accept(e)).unwrap();
    transfer
        .configure(
            100,
            RenderConfig {
                strum_ms: 10,
                ..transfer.config()
            },
            &a,
            &mut |e| sink.accept(e),
        )
        .unwrap();
    a.current = [60, 64, 67, 72];
    a.intent[2] = true;
    a.intent[3] = true;
    transfer.process(100, &a, &mut |e| sink.accept(e)).unwrap();
    black_box(transfer.snapshot());
    transfer.stop(100, &mut |e| sink.accept(e)).unwrap();
    for tick in 0..20_000u64 {
        voices.consume(&engine.tick_next()).unwrap();
        let s = voices.snapshot();
        if tick == 0 {
            renderer
                .start(12000 * tick, &s, &mut |e| sink.accept(e))
                .unwrap();
        } else {
            renderer
                .process(12000 * tick, &s, &mut |e| sink.accept(e))
                .unwrap();
        }
        black_box(renderer.snapshot());
    }
    renderer.stop(239_988_001, &mut |e| sink.accept(e)).unwrap();
    renderer
        .start(239_988_002, &voices.snapshot(), &mut |e| sink.accept(e))
        .unwrap();
    sink.reject = true;
    assert_eq!(
        renderer.stop(240_000_000, &mut |e| sink.accept(e)),
        Err(RenderError::Sink)
    );
    sink.reject = false;
    renderer.stop(240_000_001, &mut |e| sink.accept(e)).unwrap();
    renderer.recover().unwrap();
    renderer
        .reset_epoch(240_000_001, &mut |e| sink.accept(e))
        .unwrap();
    let observed = COUNTS.with(|c| c.replace(None).unwrap());
    assert_eq!(observed, (0, 0));
    assert!(sink.count > 1000);
}
