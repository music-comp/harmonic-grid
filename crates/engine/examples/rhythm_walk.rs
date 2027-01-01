//! Print a bounded, silent performance trace.
use harmonic_grid_engine::{Destination, Engine, HarmonyConfig, SourceId};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::prepare(HarmonyConfig::default())?;
    let bass = SourceId::new(2)?;
    engine.connect(Destination::Voice(0), Some(bass))?;
    for _ in 0..=16 {
        let frame = engine.tick_next();
        println!(
            "sixteenth {:2} sources {:?} destinations {:?}",
            frame.subdivision, frame.sources, frame.destinations
        );
        if let Some(event) = frame.decision {
            println!(
                "  decision {}: {} -> {} DAC {} {:?}",
                event.sequence, event.from, event.to, event.outputs.dac_byte, event.reason
            );
        }
    }
    let snapshot = engine.snapshot();
    println!(
        "current {} · decisions {} · dropped {}",
        snapshot.current, snapshot.decisions, snapshot.dropped
    );
    Ok(())
}
