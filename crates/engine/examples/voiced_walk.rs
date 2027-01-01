//! Print the silent delayed-bass fixture and bounded locked-cycle observations.
use harmonic_grid_engine::{
    Destination, Engine, HarmonyConfig, Register, SourceId, Voicing, VoicingMode, VoicingTable,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::prepare(HarmonyConfig::default())?;
    engine.connect(Destination::Harmony, Some(SourceId::new(0)?))?;
    engine.connect(Destination::Articulation, Some(SourceId::new(1)?))?;
    engine.connect(Destination::Voice(0), Some(SourceId::new(2)?))?;
    let table = VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default())?;
    let mut voices = Voicing::new(table, engine.current_index())?;
    println!("Subdivision · original member · target · current · waiting · articulation");
    for _ in 0..=10 {
        let frame = engine.tick_next();
        voices.consume(&frame)?;
        let s = voices.snapshot();
        if matches!(frame.subdivision, 0 | 4 | 8 | 9 | 10) {
            println!(
                "{} · {} · {:?} · {:?} · {:?} · {}",
                frame.subdivision, s.member, s.target, s.current, s.waiting, s.intent[1]
            );
        }
    }
    for mode in [
        VoicingMode::RootPosition,
        VoicingMode::Close,
        VoicingMode::Open,
    ] {
        let mut engine = Engine::prepare(HarmonyConfig {
            length: 8,
            q: 0.,
            locked: true,
            ..HarmonyConfig::default()
        })?;
        let table = VoicingTable::prepare(engine.space(), mode, Register::default())?;
        let mut voices = Voicing::new(table, engine.current_index())?;
        println!("{mode:?} initial {:?}", voices.snapshot().target);
        for _ in 0..=448 {
            let frame = engine.tick_next();
            voices.consume(&frame)?;
            if let Some(event) = &frame.decision
                && event.sequence <= 8
            {
                println!(
                    "  pulse {} · DAC {:02x} · {:?}",
                    event.sequence, event.outputs.dac_byte, event.reason
                );
            }
            if frame.subdivision == 224 || frame.subdivision == 448 {
                let s = voices.snapshot();
                println!(
                    "pulse {} · member {} · target {:?}",
                    frame.subdivision / 4,
                    s.member,
                    s.target
                );
            }
        }
    }
    Ok(())
}
