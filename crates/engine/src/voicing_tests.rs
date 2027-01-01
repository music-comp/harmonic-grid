use super::*;
use crate::{Engine, HarmonyConfig};
use std::collections::BTreeSet;

#[test]
fn exhaustive_candidates_and_owner_ranked_transitions() {
    let engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    for mode in [
        VoicingMode::RootPosition,
        VoicingMode::Close,
        VoicingMode::Open,
    ] {
        let table = VoicingTable::prepare(engine.space(), mode, Register::default()).unwrap();
        assert!(table.target_count() <= VOICING_CAPACITY);
        let mut expected: [BTreeSet<[u8; 4]>; MEMBERS] = std::array::from_fn(|_| BTreeSet::new());
        for (member, chord) in engine.space().members().iter().enumerate() {
            let pcs = chord.chord.pitch_classes_in_chord_order();
            let mut anchor = [48 + chord.root.as_u8(); 4];
            for i in 1..4 {
                anchor[i] = anchor[i - 1] + (pcs[i] + 12 - pcs[i - 1]) % 12;
            }
            if mode == VoicingMode::RootPosition {
                expected[member].insert(anchor);
                continue;
            }
            // Independently form the Cartesian product of each class's octave choices.
            let choices: Vec<Vec<u8>> = pcs
                .iter()
                .map(|pc| (48..=72).filter(|key| key % 12 == *pc).collect())
                .collect();
            for &a in &choices[0] {
                for &b in &choices[1] {
                    for &c in &choices[2] {
                        for &d in &choices[3] {
                            let mut keys = [a, b, c, d];
                            keys.sort();
                            let span = keys[3] - keys[0];
                            if (mode == VoicingMode::Close && span <= 12)
                                || (mode == VoicingMode::Open && span >= 13)
                            {
                                expected[member].insert(keys);
                            }
                        }
                    }
                }
            }
            let start = table.targets[table.starts[member]].keys;
            let best = expected[member]
                .iter()
                .map(|&keys| {
                    let assignment = minimal_movement(&anchor.map(note), &keys.map(note)).unwrap();
                    (
                        assignment.total_distance,
                        assignment
                            .movements
                            .iter()
                            .filter(|m| m.semitones != 0)
                            .count(),
                        keys,
                    )
                })
                .min()
                .unwrap();
            assert_eq!(start, best.2);
        }
        for (member, keys) in expected.iter().enumerate() {
            let actual: Vec<_> = table
                .targets
                .iter()
                .filter(|t| t.member == member)
                .map(|t| t.keys)
                .collect();
            assert_eq!(actual, keys.iter().copied().collect::<Vec<_>>());
        }
        for source in &table.targets {
            for (member, keys) in expected.iter().enumerate() {
                let best = keys
                    .iter()
                    .map(|&keys| {
                        let assignment =
                            minimal_movement(&source.keys.map(note), &keys.map(note)).unwrap();
                        let assigned = assignment
                            .movements
                            .iter()
                            .map(|m| m.to.absolute_semitones() as u8)
                            .collect::<Vec<_>>();
                        assert_eq!(assigned, keys);
                        (
                            assignment.total_distance,
                            assignment
                                .movements
                                .iter()
                                .filter(|m| m.semitones != 0)
                                .count(),
                            keys,
                        )
                    })
                    .min()
                    .unwrap();
                assert_eq!(table.targets[source.next[member]].keys, best.2);
                assert_eq!(table.targets[source.next[member]].member, member);
            }
        }
    }
}

#[test]
fn malformed_frames_and_reset_are_atomic() {
    let mut engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    let table =
        VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default()).unwrap();
    let mut voices = Voicing::new(table, 1).unwrap();
    for _ in 0..=4 {
        let frame = engine.tick_next();
        if frame.subdivision == 4 {
            let before = voices.snapshot();
            let mut forged = frame.clone();
            forged.decision.as_mut().unwrap().to = usize::MAX;
            assert_eq!(voices.consume(&forged), Err(VoicingError::Member));
            assert_eq!(voices.snapshot(), before);
            forged.decision.as_mut().unwrap().to = 3;
            forged.decision.as_mut().unwrap().from = 0;
            assert_eq!(voices.consume(&forged), Err(VoicingError::Frame));
            assert_eq!(voices.snapshot(), before);
        }
        voices.consume(&frame).unwrap();
    }
    let before = voices.snapshot();
    assert_eq!(voices.reset(7), Err(VoicingError::Member));
    assert_eq!(voices.snapshot(), before);
    for low in 0..=u8::MAX {
        assert_eq!(
            Register::new(low).is_ok(),
            (12..=84).contains(&low) && low % 12 == 0
        );
    }
    assert!(
        Voicing::new(
            VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default()).unwrap(),
            7
        )
        .is_err()
    );
}

#[test]
fn independently_delayed_lanes_keep_identity_through_shared_keys() {
    // Table-state fixture: independently adopt one lane from a valid prepared
    // transition while the others retain the previous complete target.
    let mut engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    let mut frame = (0..=4).map(|_| engine.tick_next()).last().unwrap();
    let table =
        VoicingTable::prepare(engine.space(), VoicingMode::Open, Register::default()).unwrap();
    let mut voices = Voicing::new(table, 1).unwrap();
    let mut shared = false;
    let mut crossed = false;
    for source in 0..voices.table.targets.len() {
        let from = &voices.table.targets[source];
        let member = from.member;
        let keys = from.keys;
        let next = from.next;
        for dest in 0..MEMBERS {
            if dest == member {
                continue;
            }
            let target = voices.table.targets[next[dest]].keys;
            for lane in 0..4 {
                let mut expected = keys;
                expected[lane] = target[lane];
                let equal = expected.windows(2).any(|p| p[0] == p[1]);
                let cross = expected.windows(2).any(|p| p[0] > p[1]);
                if !equal && !cross {
                    continue;
                }
                voices.target = source;
                voices.current = keys;
                let d = frame.decision.as_mut().unwrap();
                d.from = member;
                d.to = dest;
                frame.destinations = [true, false, false, false, false, false];
                frame.destinations[lane + 2] = true;
                voices.consume(&frame).unwrap();
                assert_eq!(voices.snapshot().current, expected);
                shared |= equal;
                crossed |= cross;
            }
        }
    }
    assert!(shared, "shared {shared}, crossed {crossed}");
}
