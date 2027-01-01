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
