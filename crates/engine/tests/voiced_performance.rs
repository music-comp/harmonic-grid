use harmonic_grid_engine::{
    Destination, Engine, HarmonyConfig, PulseKind, Register, SourceId, Voicing, VoicingMode,
    VoicingTable,
};

fn prepared(config: HarmonyConfig, mode: VoicingMode, register: Register) -> (Engine, Voicing) {
    let engine = Engine::prepare(config).unwrap();
    let table = VoicingTable::prepare(engine.space(), mode, register).unwrap();
    let voices = Voicing::new(table, config.start).unwrap();
    (engine, voices)
}
fn fixture(legato: bool) -> (Engine, Voicing) {
    let (mut engine, voices) = prepared(
        HarmonyConfig::default(),
        VoicingMode::Close,
        Register::default(),
    );
    engine
        .connect(Destination::Harmony, Some(SourceId::new(0).unwrap()))
        .unwrap();
    if !legato {
        engine
            .connect(Destination::Articulation, Some(SourceId::new(1).unwrap()))
            .unwrap();
    }
    engine
        .connect(Destination::Voice(0), Some(SourceId::new(2).unwrap()))
        .unwrap();
    (engine, voices)
}

#[test]
fn delayed_bass_articulation_and_legato_have_exact_stable_lanes() {
    let (mut a, mut av) = fixture(false);
    let (mut b, mut bv) = fixture(true);
    for tick in 0..=16 {
        av.consume(&a.tick_next()).unwrap();
        bv.consume(&b.tick_next()).unwrap();
        let s = av.snapshot();
        let l = bv.snapshot();
        assert_eq!(
            (s.member, s.target, s.current, s.waiting),
            (l.member, l.target, l.current, l.waiting)
        );
        match tick {
            0 => {
                assert_eq!(s.target, [50, 53, 57, 60]);
                assert_eq!(s.current, s.target);
            }
            4 => {
                assert_eq!(s.member, 3);
                assert_eq!(s.target, [52, 53, 57, 60]);
                assert_eq!(s.current, [50, 53, 57, 60]);
                assert!(s.waiting[0]);
            }
            8 | 9 => {
                assert_eq!(s.member, 5);
                assert_eq!(s.target, [52, 55, 57, 60]);
                assert_eq!(s.current, [50, 55, 57, 60]);
                assert_eq!(s.waiting, [true, false, false, false]);
                assert_eq!(s.intent[1], tick == 9);
            }
            10 => {
                assert_eq!(s.current, [52, 55, 57, 60]);
                assert_eq!(s.waiting, [false; 4]);
            }
            _ => {}
        }
    }
}

#[test]
fn obsolete_bass_target_is_skipped() {
    let config = HarmonyConfig {
        q: 1.,
        ..HarmonyConfig::default()
    };
    let (mut e, mut v) = prepared(config, VoicingMode::Close, Register::default());
    let id = SourceId::new(2).unwrap();
    let mut source = e.source(id);
    source.kind = PulseKind::Division {
        period: 32,
        phase: 18,
    };
    e.configure_source(id, source).unwrap();
    e.connect(Destination::Voice(0), Some(id)).unwrap();
    for tick in 0..=18 {
        let f = e.tick_next();
        v.consume(&f).unwrap();
        let s = v.snapshot();
        if tick == 4 {
            assert_eq!(s.member, 3);
            assert_eq!(s.target[0], 52);
        }
        if tick == 16 {
            assert_eq!(s.member, 1);
            assert_eq!(s.target[0], 50);
        }
        if tick == 18 {
            assert!(s.intent[2]);
            assert_eq!(s.current[0], 50);
        }
    }
}

#[test]
fn each_voice_route_is_independent_and_fanout_is_ordered() {
    let (mut baseline, mut basev) = prepared(
        HarmonyConfig::default(),
        VoicingMode::Close,
        Register::default(),
    );
    for lane in 0..4 {
        let (mut e, mut v) = prepared(
            HarmonyConfig::default(),
            VoicingMode::Close,
            Register::default(),
        );
        let (mut reference, mut reference_voices) = prepared(
            HarmonyConfig::default(),
            VoicingMode::Close,
            Register::default(),
        );
        e.connect(Destination::Voice(lane), Some(SourceId::new(2).unwrap()))
            .unwrap();
        for _ in 0..100 {
            let f = e.tick_next();
            let r = reference.tick_next();
            assert_eq!(f.decision, r.decision);
            v.consume(&f).unwrap();
            reference_voices.consume(&r).unwrap();
            let s = v.snapshot();
            assert_eq!(s.target, reference_voices.snapshot().target);
            for i in 0..4 {
                if i != lane {
                    assert_eq!(s.current[i], s.target[i]);
                }
            }
            if let Some(d) = f.decision {
                assert_eq!(s.member, d.to);
            }
        }
    }
    for _ in 0..40 {
        basev.consume(&baseline.tick_next()).unwrap();
    }
    let all = Some(SourceId::new(0).unwrap());
    for dest in Destination::ALL {
        baseline.connect(dest, all).unwrap();
    }
    for _ in 0..20 {
        let f = baseline.tick_next();
        basev.consume(&f).unwrap();
        let s = basev.snapshot();
        if f.destinations[0] {
            assert!(f.destinations.iter().all(|&x| x));
            assert_eq!(s.current, s.target);
        }
    }
    baseline.reset_routes();
    let f = baseline.tick_next();
    basev.consume(&f).unwrap();
    assert_eq!(basev.snapshot().current, basev.snapshot().target);
}

#[test]
fn locked_cycles_remain_registered_in_every_mode_and_window() {
    for mode in [
        VoicingMode::RootPosition,
        VoicingMode::Close,
        VoicingMode::Open,
    ] {
        for low in (12..=84).step_by(12) {
            let register = Register::new(low).unwrap();
            let config = HarmonyConfig {
                length: 8,
                q: 0.,
                locked: true,
                ..HarmonyConfig::default()
            };
            let (mut e, mut v) = prepared(config, mode, register);
            for t in 0..=448 {
                let f = e.tick_next();
                v.consume(&f).unwrap();
                let s = v.snapshot();
                assert!(
                    s.target
                        .iter()
                        .chain(s.current.iter())
                        .all(|&k| (low..=low + 24).contains(&k))
                );
                if t == 0 {
                    assert_eq!(s.current, s.target);
                }
                if t == 224 || t == 448 {
                    assert_eq!(s.member, 1);
                    let default: [u8; 4] = match mode {
                        VoicingMode::RootPosition => [50, 53, 57, 60],
                        VoicingMode::Close => [48, 50, 53, 57],
                        VoicingMode::Open => [48, 50, 57, 65],
                    };
                    let expected = default.map(|k| (i16::from(k) + i16::from(low) - 48) as u8);
                    assert_eq!(s.target, expected, "{mode:?} low {low} tick {t}");
                }
            }
        }
    }
}
