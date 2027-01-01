//! Print actual silent renderer events for the delayed-bass and legato variants.
use harmonic_grid_engine::{
    Destination, Duration, Engine, EventLog, HarmonyConfig, NoteRenderer, Register, RenderConfig,
    SourceId, Voicing, VoicingMode, VoicingTable,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for legato in [false, true] {
        println!(
            "\n{} · 60 BPM · 48 kHz",
            if legato {
                "Legato"
            } else {
                "Delayed bass + articulation"
            }
        );
        let mut engine = Engine::prepare(HarmonyConfig::default())?;
        engine.connect(Destination::Harmony, Some(SourceId::new(0)?))?;
        if !legato {
            engine.connect(Destination::Articulation, Some(SourceId::new(1)?))?;
        }
        engine.connect(Destination::Voice(0), Some(SourceId::new(2)?))?;
        let table = VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default())?;
        let mut voices = Voicing::new(table, 1)?;
        let mut renderer = NoteRenderer::default();
        let mut log = EventLog::default();
        for tick in 0..=10 {
            voices.consume(&engine.tick_next())?;
            let v = voices.snapshot();
            let sample = tick * 12000;
            let before = log.total();
            if tick == 0 {
                renderer.start(sample, &v, &mut |e| log.record(e))?;
            } else {
                renderer.process(sample, &v, &mut |e| log.record(e))?;
            }
            let s = renderer.snapshot();
            println!(
                "tick {tick:2} @ {sample:6} · member {} · target {:?} · current {:?} · waiting {:?} · owned {:?}",
                v.member,
                v.target,
                v.current,
                v.waiting,
                s.owned.map(|o| o.map(|o| o.note.key))
            );
            for index in before..log.total() {
                if let Some(e) = log.get(index as usize) {
                    println!("  {e:?}");
                }
            }
        }
    }
    println!("\nFinite duration, detached gap and strum, then panic");
    let engine = Engine::prepare(HarmonyConfig::default())?;
    let table = VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default())?;
    let voices = Voicing::new(table, 1)?.snapshot();
    let mut renderer = NoteRenderer::new(RenderConfig {
        duration: Duration::Millis(80),
        detached_ms: 10,
        strum_ms: 20,
        retrigger: true,
        ..RenderConfig::default()
    })?;
    let mut log = EventLog::default();
    renderer.start(0, &voices, &mut |e| log.record(e))?;
    renderer.flush_before(1500, &mut |e| log.record(e))?;
    println!("before panic {:?}", renderer.snapshot());
    renderer.panic(1500, &mut |e| log.record(e))?;
    renderer.flush_before(10000, &mut |e| log.record(e))?;
    for i in 0..log.total() as usize {
        println!("  {:?}", log.get(i).unwrap());
    }
    println!("after panic {:?}", renderer.snapshot());
    Ok(())
}
