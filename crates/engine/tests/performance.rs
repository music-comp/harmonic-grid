use harmonic_grid_engine::*;
use music_comp_mt::harmony::{DiatonicRelation, HarmonicSpace};
use oxurack_mod_turingmachine::TuringMachine;

fn id(n: usize) -> SourceId {
    SourceId::new(n).unwrap()
}
fn engine() -> Engine {
    Engine::prepare(HarmonyConfig::default()).unwrap()
}

#[test]
fn golden_quarters_match_timed_subdivisions() {
    let mut manual = engine();
    let mut timed = engine();
    let mut expected = Vec::new();
    for _ in 0..4 {
        if manual.snapshot().next_subdivision == 0 {
            manual.tick_next();
        }
        for _ in 0..4 {
            if let Some(d) = manual.tick_next().decision {
                expected.push(d);
            }
        }
    }
    let actual: Vec<_> = (0..=16)
        .filter_map(|_| timed.tick_next().decision)
        .collect();
    assert_eq!(expected, actual);
    assert_eq!(
        actual
            .iter()
            .map(|e| e.outputs.dac_byte)
            .collect::<Vec<_>>(),
        [63, 127, 255, 254]
    );
    assert_eq!(
        actual.iter().map(|e| e.outputs.gate).collect::<Vec<_>>(),
        [true, true, true, false]
    );
    assert_eq!(
        actual.iter().map(|e| e.to).collect::<Vec<_>>(),
        [3, 5, 3, 3]
    );
    assert_eq!(actual[3].reason, Reason::GateHold);
    let mut pitches = timed.current().chord.pitch_classes_in_chord_order();
    pitches.sort();
    assert_eq!(pitches, [0, 4, 5, 9]);
}

#[test]
fn fanout_coalesces_and_disconnection_preserves_other_routes() {
    let mut e = engine();
    for dest in [
        Destination::Harmony,
        Destination::Articulation,
        Destination::Voice(0),
    ] {
        e.connect(dest, Some(id(0))).unwrap();
    }
    let frames: Vec<_> = (0..=4).map(|_| e.tick_next()).collect();
    assert!(frames[0].decision.is_none());
    assert_eq!(frames[4].destinations, [true, true, true, true, true, true]);
    assert_eq!(e.snapshot().decisions, 1);
    e.connect(Destination::Harmony, None).unwrap();
    assert_eq!(e.route(Destination::Articulation).unwrap(), Some(id(0)));
    assert_eq!(e.route(Destination::Voice(0)).unwrap(), Some(id(0)));
    for _ in 5..8 {
        e.tick_next();
    }
    let restored = e.tick_next();
    assert_eq!(restored.destinations, [true, true, true, true, true, true]);
    assert_eq!(e.snapshot().decisions, 2);
    for (dest, source) in Destination::ALL.into_iter().zip(0..6) {
        e.connect(dest, Some(id(source))).unwrap();
    }
    for (dest, source) in Destination::ALL.into_iter().zip(0..6) {
        assert_eq!(e.route(dest).unwrap(), Some(id(source)));
    }
    e.reset_routes();
    assert!(
        Destination::ALL
            .into_iter()
            .all(|d| e.route(d).unwrap().is_none())
    );
}

#[test]
fn unpatched_voices_follow_initial_and_harmony_opportunities() {
    let mut e = engine();
    for t in 0..=8 {
        let frame = e.tick_next();
        let due = t % 4 == 0;
        assert_eq!(frame.destinations[0], t > 0 && due);
        assert!(!frame.destinations[1]);
        assert_eq!(frame.destinations[2..], [due; 4]);
    }
}

#[test]
fn euclidean_rotation_and_real_turing_streams() {
    let hits = |p, s, r| {
        (0..s as u64)
            .filter(|&i| euclidean_hit(i, p, s, r))
            .collect::<Vec<_>>()
    };
    assert_eq!(hits(5, 16, 0), [0, 4, 7, 10, 13]);
    assert_eq!(hits(5, 16, 1), [1, 5, 8, 11, 14]);
    assert!(hits(0, 16, 0).is_empty());
    assert_eq!(hits(16, 16, 4).len(), 16);
    let mut e = engine();
    let config = e.source(id(5));
    let mut reference = TuringMachine::with_seed(config.seed);
    reference.try_set_physical_length(config.length).unwrap();
    reference.set_inversion_probability(config.q);
    for dest in Destination::ALL {
        e.connect(dest, Some(id(5))).unwrap();
    }
    for n in 0..512 {
        let frame = e.tick_next();
        let output = reference.tick();
        assert_eq!(e.source_output(id(5)), Some(&output));
        assert_eq!(frame.sources[5], output.pulses_mk2.stages[0]);
        assert_eq!(frame.destinations[1..], [frame.sources[5]; 5]);
        assert_eq!(frame.decision.is_some(), n > 0 && frame.sources[5]);
    }
}

#[test]
fn source_edits_and_routes_do_not_advance_unrelated_streams() {
    let (mut a, mut b) = (engine(), engine());
    for e in [&mut a, &mut b] {
        e.connect(Destination::Articulation, Some(id(1))).unwrap();
        e.connect(Destination::Voice(0), Some(id(5))).unwrap();
        e.connect(Destination::Voice(1), Some(id(5))).unwrap();
    }
    for n in 0..128 {
        if n == 17 {
            let mut c = a.source(id(1));
            c.kind = PulseKind::Euclidean {
                pulses: 3,
                steps: 16,
                rotation: 1,
            };
            a.configure_source(id(1), c).unwrap();
            a.connect(Destination::Voice(0), Some(id(3))).unwrap();
        }
        let (x, y) = (a.tick_next(), b.tick_next());
        assert_eq!(x.decision, y.decision);
        assert_eq!(x.sources[5], y.sources[5]);
        assert_eq!(x.destinations[3], y.destinations[3]);
        assert_eq!(a.source_output(id(5)), b.source_output(id(5)));
    }
}

#[test]
fn invalid_edits_are_atomic_including_future_rng() {
    let (mut a, mut b) = (engine(), engine());
    assert_eq!(SourceId::new(6), Err(ConfigError::Source));
    assert_eq!(
        a.connect(Destination::Voice(4), Some(id(0))),
        Err(ConfigError::Voice)
    );
    for kind in [
        PulseKind::Division {
            period: 0,
            phase: 0,
        },
        PulseKind::Division {
            period: 4,
            phase: 4,
        },
        PulseKind::Euclidean {
            pulses: 0,
            steps: 0,
            rotation: 0,
        },
        PulseKind::Euclidean {
            pulses: 5,
            steps: 4,
            rotation: 0,
        },
        PulseKind::Euclidean {
            pulses: 1,
            steps: 4,
            rotation: 4,
        },
        PulseKind::Turing { stage: 7 },
    ] {
        let c = SourceConfig {
            kind,
            ..a.source(id(5))
        };
        assert!(a.configure_source(id(5), c).is_err());
    }
    let bad = SourceConfig {
        q: f32::NAN,
        ..a.source(id(5))
    };
    assert_eq!(
        a.configure_source(id(5), bad),
        Err(ConfigError::Probability)
    );
    assert_eq!(
        a.set_parameters(7, 0.5, false, false),
        Err(ConfigError::Length)
    );
    assert_eq!(
        a.restart(HarmonyConfig {
            start: 7,
            ..HarmonyConfig::default()
        }),
        Err(ConfigError::Start)
    );
    for _ in 0..128 {
        assert_eq!(a.tick_next(), b.tick_next());
        assert_eq!(a.source_output(id(5)), b.source_output(id(5)));
    }
}

#[test]
fn long_run_matches_real_turing_and_graph_beyond_ring_capacity() {
    fn assert_send<T: Send>() {}
    assert_send::<Engine>();
    assert_send::<Snapshot>();
    let mut e = engine();
    let mut reference = TuringMachine::with_seed(42);
    let mut current = 1;
    let mut visits = Vec::new();
    for t in 0..=20_000 {
        let frame = e.tick_next();
        if t > 0 && t % 4 == 0 {
            let output = reference.tick();
            let choices = e.space().graph().neighbors(current).unwrap();
            let to = if output.gate && !choices.is_empty() {
                let candidate = (current + if output.dac_byte < 128 { 2 } else { 5 }) % 7;
                assert!(choices.contains(&candidate));
                candidate
            } else {
                current
            };
            let decision = frame.decision.unwrap();
            assert_eq!(
                (decision.from, decision.to, &decision.outputs),
                (current, to, &output)
            );
            visits.push(to);
            current = to;
        } else {
            assert!(frame.decision.is_none());
        }
    }
    let s = e.snapshot();
    assert_eq!(
        (s.decisions, s.dropped, s.window_start, s.current),
        (5000, 4744, 4745, current)
    );
    for (i, &to) in visits[4744..].iter().enumerate() {
        let event = e.event(i).unwrap();
        assert_eq!((event.sequence, event.to), (4745 + i as u64, to));
    }
    assert!(e.event(256).is_none());
}

#[test]
fn block_partitions_and_tempo_segments_are_causal() {
    let schedule = |partition: usize| {
        let mut absolute = 0;
        let mut ticks = Vec::new();
        while absolute < 96001 {
            let frames = partition.min(96001 - absolute);
            let mut out = [ClockTick::default(); 32];
            let n = schedule_block(
                BlockTime {
                    start_quarter: absolute as f64 / 24000.,
                    bpm: 120.,
                    sample_rate: 48000.,
                    frames,
                },
                &mut out,
            )
            .unwrap();
            ticks.extend(out[..n].iter().map(|t| (t.subdivision, absolute + t.frame)));
            absolute += frames;
        }
        ticks
    };
    let expected: Vec<_> = (0..=16).map(|n| (n, n as usize * 6000)).collect();
    for size in [1, 63, 256, 512, 1024] {
        assert_eq!(schedule(size), expected);
    }
    let mut out = [ClockTick::default(); 32];
    let t = BlockTime {
        start_quarter: 0.,
        bpm: 60.,
        sample_rate: 48000.,
        frames: 8192,
    };
    assert_eq!(schedule_block(t, &mut out).unwrap(), 1);
    assert_eq!(
        out[0],
        ClockTick {
            subdivision: 0,
            frame: 0
        }
    );
    let next = BlockTime {
        start_quarter: 1.,
        bpm: 120.,
        frames: 6001,
        ..t
    };
    assert_eq!(schedule_block(next, &mut out).unwrap(), 2);
    assert_eq!(
        &out[..2],
        &[
            ClockTick {
                subdivision: 4,
                frame: 0
            },
            ClockTick {
                subdivision: 5,
                frame: 6000
            }
        ]
    );
    let before = out;
    assert_eq!(
        schedule_block(next, &mut out[..1]),
        Err(ClockError::Capacity { needed: 2 })
    );
    assert_eq!(out, before);
    for bad in [
        BlockTime {
            start_quarter: f64::NAN,
            ..t
        },
        BlockTime {
            bpm: f64::INFINITY,
            ..t
        },
        BlockTime {
            sample_rate: 0.,
            ..t
        },
        BlockTime { frames: 0, ..t },
        BlockTime {
            start_quarter: -1.,
            ..t
        },
    ] {
        assert_eq!(schedule_block(bad, &mut out), Err(ClockError::InvalidTime));
        assert_eq!(out, before);
    }
}

#[test]
fn fractional_tempo_partitions_use_first_causal_sample() {
    let bpm = 137.;
    let end = 96_001;
    let expected: Vec<_> = (0..=18u64)
        .map(|n| {
            (
                n,
                (n as f64 * 48_000. * 60. / (bpm * 4.) - 1e-9).ceil() as usize,
            )
        })
        .filter(|(_, frame)| *frame < end)
        .collect();
    for size in [1, 63, 256, 512, 1024] {
        let mut actual = Vec::new();
        let mut absolute = 0;
        while absolute < end {
            let frames = size.min(end - absolute);
            let mut out = [ClockTick::default(); 32];
            let count = schedule_block(
                BlockTime {
                    start_quarter: absolute as f64 * bpm / (48_000. * 60.),
                    bpm,
                    sample_rate: 48_000.,
                    frames,
                },
                &mut out,
            )
            .unwrap();
            actual.extend(
                out[..count]
                    .iter()
                    .map(|tick| (tick.subdivision, absolute + tick.frame)),
            );
            absolute += frames;
        }
        assert_eq!(actual, expected, "partition {size}");
    }
}

#[test]
fn relation_and_restart_preserve_routes_and_real_choices() {
    let mut e = engine();
    e.connect(Destination::Voice(3), Some(id(4))).unwrap();
    e.restart(HarmonyConfig {
        start: 0,
        relation: DiatonicRelation::Semitone,
        seed: 99,
        ..HarmonyConfig::default()
    })
    .unwrap();
    assert_eq!(e.route(Destination::Voice(3)).unwrap(), Some(id(4)));
    assert!(e.choices().is_empty());
    for _ in 0..=4 {
        e.tick_next();
    }
    assert_eq!(e.event(0).unwrap().reason, Reason::NoChoices);
    let choices = e.space().graph().neighbors(0).unwrap();
    assert!(choices.is_empty());
}

#[test]
fn lfo_lock_and_visual_gap_preserve_replay() {
    let mut e = engine();
    let mut tm = TuringMachine::with_seed(42);
    e.set_parameters(16, 0.5, false, true).unwrap();
    for n in 0..32 {
        let q = e.effective_q();
        if n % 8 == 0 {
            assert!((q - [0.5, 0.625, 0.5, 0.375][n / 8]).abs() < 1e-6);
        }
        tm.set_inversion_probability(q);
        let expected = tm.tick();
        let mut decision = None;
        for _ in 0..if n == 0 { 5 } else { 4 } {
            if let Some(d) = e.tick_next().decision {
                decision = Some(d);
            }
        }
        assert_eq!(decision.unwrap().outputs, expected);
    }
    e.set_parameters(8, 0.8, true, true).unwrap();
    tm.try_set_physical_length(8).unwrap();
    tm.set_inversion_probability(0.);
    assert_eq!(e.effective_q(), 0.);
    let expected = tm.tick();
    let decision = (0..4).find_map(|_| e.tick_next().decision).unwrap();
    assert_eq!(decision.outputs, expected);
    e.set_parameters(8, 0.8, false, false).unwrap();
    tm.set_inversion_probability(0.8);
    let expected = tm.tick();
    let decision = (0..4).find_map(|_| e.tick_next().decision).unwrap();
    assert_eq!(decision.outputs, expected);

    let mut clock = VisualClock::default();
    clock.start(0., 120.);
    assert!(!clock.due(0.12, 120.));
    assert!(clock.due(0.125, 120.));
    assert!(!clock.due(2., 120.));
    assert!(clock.due(2.125, 120.));
    assert!(!clock.due(1., 120.));
    clock.stop();
    assert!(!clock.due(1.125, 120.));
}

#[test]
fn alternate_relation_seed_restart_and_locked_fixture() {
    let mut e = engine();
    let original: Vec<_> = (0..=16).filter_map(|_| e.tick_next().decision).collect();
    e.restart(HarmonyConfig::default()).unwrap();
    let replay: Vec<_> = (0..=16).filter_map(|_| e.tick_next().decision).collect();
    assert_eq!(original, replay);

    let mut other = Engine::prepare(HarmonyConfig {
        seed: 99,
        ..HarmonyConfig::default()
    })
    .unwrap();
    let mut default = engine();
    let a: Vec<_> = (0..=128)
        .filter_map(|_| default.tick_next().decision)
        .collect();
    let b: Vec<_> = (0..=128)
        .filter_map(|_| other.tick_next().decision)
        .collect();
    assert_ne!(a, b);

    e.restart(HarmonyConfig {
        relation: DiatonicRelation::RootFifth,
        ..HarmonyConfig::default()
    })
    .unwrap();
    let fifth = (0..=4)
        .filter_map(|_| e.tick_next().decision)
        .next()
        .unwrap();
    assert_eq!((fifth.from, fifth.to, fifth.outputs.dac_byte), (1, 4, 63));
    assert_eq!(fifth.choices.as_slice()[0], 4);

    e.restart(HarmonyConfig {
        length: 8,
        locked: true,
        ..HarmonyConfig::default()
    })
    .unwrap();
    let locked: Vec<_> = (0..=32).filter_map(|_| e.tick_next().decision).collect();
    assert_eq!(
        locked
            .iter()
            .map(|d| d.outputs.dac_byte)
            .collect::<Vec<_>>(),
        [0x3f, 0x7e, 0xfc, 0xf9, 0xf3, 0xe7, 0xcf, 0x9f]
    );
    assert_eq!(
        locked.iter().map(|d| d.to).collect::<Vec<_>>(),
        [3, 3, 3, 1, 6, 4, 2, 0]
    );
    assert_eq!(
        locked.iter().filter(|d| d.reason == Reason::Move).count(),
        6
    );
}
