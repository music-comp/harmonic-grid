use harmonic_grid_engine::*;

#[derive(Default)]
struct Recorder {
    events: Vec<NoteEvent>,
    fail: Option<usize>,
    attempts: usize,
}
impl Recorder {
    fn accept(&mut self, e: NoteEvent) -> Result<(), ()> {
        let i = self.attempts;
        self.attempts += 1;
        if self.fail == Some(i) {
            return Err(());
        }
        self.events.push(e);
        Ok(())
    }
}
fn key(k: u8) -> NoteKey {
    NoteKey { channel: 0, key: k }
}
fn ev(sample: u64, kind: NoteKind, k: u8) -> NoteEvent {
    NoteEvent {
        sample,
        kind,
        note: key(k),
        velocity: if kind == NoteKind::On { 96 } else { 0 },
    }
}
fn initial() -> VoiceSnapshot {
    let e = Engine::prepare(HarmonyConfig::default()).unwrap();
    let table = VoicingTable::prepare(e.space(), VoicingMode::Close, Register::default()).unwrap();
    Voicing::new(table, 1).unwrap().snapshot()
}
fn changed(mut s: VoiceSnapshot, keys: [u8; 4], intent: [bool; 6]) -> VoiceSnapshot {
    s.current = keys;
    s.target = keys;
    s.waiting = [false; 4];
    s.intent = intent;
    s
}
fn fixture(legato: bool) -> (Vec<NoteEvent>, Vec<RenderSnapshot>) {
    let mut e = Engine::prepare(HarmonyConfig::default()).unwrap();
    e.connect(Destination::Harmony, Some(SourceId::new(0).unwrap()))
        .unwrap();
    if !legato {
        e.connect(Destination::Articulation, Some(SourceId::new(1).unwrap()))
            .unwrap();
    }
    e.connect(Destination::Voice(0), Some(SourceId::new(2).unwrap()))
        .unwrap();
    let table = VoicingTable::prepare(e.space(), VoicingMode::Close, Register::default()).unwrap();
    let mut voices = Voicing::new(table, 1).unwrap();
    let mut renderer = NoteRenderer::default();
    let mut out = Recorder::default();
    let mut snapshots = Vec::new();
    for tick in 0..=10 {
        let frame = e.tick_next();
        voices.consume(&frame).unwrap();
        let s = voices.snapshot();
        let t = tick * 12_000;
        if tick == 0 {
            renderer.start(t, &s, &mut |n| out.accept(n)).unwrap();
        } else {
            renderer.process(t, &s, &mut |n| out.accept(n)).unwrap();
        }
        snapshots.push(renderer.snapshot());
    }
    (out.events, snapshots)
}

#[test]
fn exact_delayed_bass_and_legato_events_and_ownership() {
    use NoteKind::{Off, On};
    let (actual, states) = fixture(false);
    let mut expected = vec![
        ev(0, On, 50),
        ev(0, On, 53),
        ev(0, On, 57),
        ev(0, On, 60),
        ev(96_000, Off, 53),
        ev(96_000, On, 55),
    ];
    for k in [50, 55, 57, 60] {
        expected.push(ev(108_000, Off, k));
    }
    for k in [50, 55, 57, 60] {
        expected.push(ev(108_000, On, k));
    }
    expected.extend([ev(120_000, Off, 50), ev(120_000, On, 52)]);
    assert_eq!(actual, expected);
    for (tick, keys) in [
        (0, [50, 53, 57, 60]),
        (4, [50, 53, 57, 60]),
        (8, [50, 55, 57, 60]),
        (9, [50, 55, 57, 60]),
        (10, [52, 55, 57, 60]),
    ] {
        assert_eq!(states[tick].owned.map(|o| o.unwrap().note.key), keys);
    }
    let (legato, other) = fixture(true);
    expected.retain(|e| e.sample != 108_000);
    assert_eq!(legato, expected);
    assert_eq!(
        states.iter().map(|s| s.adopted).collect::<Vec<_>>(),
        other.iter().map(|s| s.adopted).collect::<Vec<_>>()
    );
}

#[test]
fn shared_keys_transfer_and_expire_independently() {
    use NoteKind::{Off, On};
    let mut r = NoteRenderer::new(RenderConfig {
        duration: Duration::Millis(10),
        ..RenderConfig::default()
    })
    .unwrap();
    let mut out = Recorder::default();
    let base = changed(initial(), [50, 50, 57, 60], [false; 6]);
    r.start(0, &base, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events, [ev(0, On, 50), ev(0, On, 57), ev(0, On, 60)]);
    let mut next = changed(base, [52, 50, 57, 60], [false; 6]);
    r.process(100, &next, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.last(), Some(&ev(100, On, 52)));
    assert_eq!(r.snapshot().owned[1].unwrap().note, key(50));
    next = changed(next, [52, 52, 57, 60], [false; 6]);
    r.process(200, &next, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.last(), Some(&ev(200, Off, 50)));
    r.flush_before(481, &mut |e| out.accept(e)).unwrap();
    assert_eq!(r.snapshot().owned[0].unwrap().note, key(52));
    assert_eq!(r.snapshot().owned[1].unwrap().note, key(52));
    r.flush_before(581, &mut |e| out.accept(e)).unwrap();
    assert_eq!(r.snapshot().owned[0], None);
    assert_eq!(r.snapshot().owned[1].unwrap().note, key(52));
    assert!(!out.events.contains(&ev(580, Off, 52)));
    r.flush_before(681, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.last(), Some(&ev(680, Off, 52)));
    assert!(r.snapshot().owned.iter().all(Option::is_none));
}

#[test]
fn shared_transfer_sustains_and_explicit_shared_retrigger_coalesces() {
    use NoteKind::{Off, On};
    let mut r = NoteRenderer::default();
    let mut out = Recorder::default();
    let a = changed(initial(), [50, 53, 57, 60], [false; 6]);
    r.start(0, &a, &mut |e| out.accept(e)).unwrap();
    let b = changed(a, [53, 50, 57, 60], [false; 6]);
    r.process(10, &b, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.len(), 4);
    let c = changed(b, [53, 53, 57, 60], [false; 6]);
    r.process(20, &c, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.last(), Some(&ev(20, Off, 50)));
    let mut d = c;
    d.intent[1] = true;
    let start = out.events.len();
    r.process(30, &d, &mut |e| out.accept(e)).unwrap();
    assert_eq!(
        &out.events[start..],
        &[
            ev(30, Off, 53),
            ev(30, Off, 57),
            ev(30, Off, 60),
            ev(30, On, 53),
            ev(30, On, 57),
            ev(30, On, 60)
        ]
    );
}

#[test]
fn retrigger_duration_gap_strum_cancel_and_lifecycle() {
    use NoteKind::{Off, On};
    let config = RenderConfig {
        duration: Duration::Millis(10),
        retrigger: true,
        detached_ms: 2,
        strum_ms: 3,
        ..RenderConfig::default()
    };
    let mut r = NoteRenderer::new(config).unwrap();
    let mut out = Recorder::default();
    let a = initial();
    r.start(0, &a, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events, [ev(0, On, 50)]);
    assert_eq!(
        r.snapshot().pending.map(|p| p.map(|p| p.sample)),
        [None, Some(144), Some(288), Some(432)]
    );
    let b = changed(a, [52, 55, 57, 60], [false; 6]);
    r.process(100, &b, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.last(), Some(&ev(100, Off, 50)));
    r.flush_before(433, &mut |e| out.accept(e)).unwrap();
    assert!(!out.events.contains(&ev(144, On, 53)));
    assert!(out.events.contains(&ev(288, On, 57)));
    let mut pulse = b;
    pulse.intent[2] = true;
    r.process(500, &pulse, &mut |e| out.accept(e)).unwrap();
    assert!(r.snapshot().pending[0].is_some());
    r.panic(510, &mut |e| out.accept(e)).unwrap();
    assert_eq!(r.snapshot().status, RenderStatus::Stopped);
    assert!(r.snapshot().pending.iter().all(Option::is_none));
    assert!(r.snapshot().owned.iter().all(Option::is_none));
    let n = out.events.len();
    r.flush_before(100_000, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.len(), n);
    r.reset_epoch(100_000, &mut |e| out.accept(e)).unwrap();
    r.start(0, &a, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.last(), Some(&ev(0, On, 50)));
}

#[test]
fn every_partial_sink_failure_retains_exact_accepted_keys() {
    use NoteKind::{Off, On};
    let a = initial();
    for fail in 0..4 {
        let mut r = NoteRenderer::default();
        let mut out = Recorder {
            fail: Some(fail),
            ..Recorder::default()
        };
        assert_eq!(
            r.start(0, &a, &mut |e| out.accept(e)),
            Err(RenderError::Sink)
        );
        assert_eq!(r.snapshot().status, RenderStatus::Fault);
        let owned: Vec<_> = r
            .snapshot()
            .owned
            .iter()
            .flatten()
            .map(|o| o.note.key)
            .collect();
        assert_eq!(owned, [50, 53, 57, 60][..fail]);
        assert_eq!(
            r.start(0, &a, &mut |e| out.accept(e)),
            Err(RenderError::Fault)
        );
        out.fail = None;
        r.stop(1, &mut |e| out.accept(e)).unwrap();
        assert_eq!(r.snapshot().status, RenderStatus::Fault);
        r.recover().unwrap();
        assert_eq!(r.snapshot().status, RenderStatus::Stopped);
        let expected: Vec<_> = [50, 53, 57, 60][..fail]
            .iter()
            .map(|&k| ev(1, Off, k))
            .collect();
        assert_eq!(&out.events[fail..], expected);
    }
    for fail in 0..8 {
        let mut r = NoteRenderer::default();
        let mut out = Recorder::default();
        r.start(0, &a, &mut |e| out.accept(e)).unwrap();
        out.fail = Some(4 + fail);
        let mut pulse = a;
        pulse.intent[1] = true;
        assert_eq!(
            r.process(10, &pulse, &mut |e| out.accept(e)),
            Err(RenderError::Sink)
        );
        let owned: Vec<_> = r
            .snapshot()
            .owned
            .iter()
            .flatten()
            .map(|o| o.note.key)
            .collect();
        let keys = [50, 53, 57, 60];
        let mut expected = if fail < 4 {
            keys[fail..].to_vec()
        } else {
            keys[..fail - 4].to_vec()
        };
        expected.sort();
        let mut owned = owned;
        owned.sort();
        assert_eq!(owned, expected, "failure {fail}");
        assert_eq!(
            out.events[4..].iter().filter(|e| e.kind == On).count(),
            fail.saturating_sub(4)
        );
        out.fail = None;
        let before = out.events.len();
        r.stop(11, &mut |e| out.accept(e)).unwrap();
        assert!(out.events[before..].iter().all(|e| e.kind == Off));
        r.recover().unwrap();
    }
    for fail in 0..4 {
        let mut r = NoteRenderer::default();
        let mut out = Recorder::default();
        r.start(0, &a, &mut |e| out.accept(e)).unwrap();
        out.fail = Some(4 + fail);
        assert_eq!(r.stop(10, &mut |e| out.accept(e)), Err(RenderError::Sink));
        assert_eq!(r.snapshot().owned.iter().flatten().count(), 1);
        assert_eq!(r.recover(), Err(RenderError::Fault));
        out.fail = None;
        let before = out.attempts;
        r.stop(11, &mut |e| out.accept(e)).unwrap();
        assert_eq!(out.attempts - before, 1);
        r.recover().unwrap();
    }
}

#[test]
fn invalid_input_config_overflow_and_channel_change() {
    let a = initial();
    for config in [
        RenderConfig {
            channel: 16,
            ..RenderConfig::default()
        },
        RenderConfig {
            velocity: 0,
            ..RenderConfig::default()
        },
        RenderConfig {
            duration: Duration::Millis(0),
            ..RenderConfig::default()
        },
        RenderConfig {
            duration: Duration::Millis(10001),
            ..RenderConfig::default()
        },
        RenderConfig {
            detached_ms: 251,
            ..RenderConfig::default()
        },
        RenderConfig {
            strum_ms: 251,
            ..RenderConfig::default()
        },
        RenderConfig {
            sample_rate: f64::NAN,
            ..RenderConfig::default()
        },
    ] {
        assert!(NoteRenderer::new(config).is_err());
    }
    let mut r = NoteRenderer::default();
    let mut out = Recorder::default();
    r.start(0, &a, &mut |e| out.accept(e)).unwrap();
    let before = r.snapshot();
    let mut bad = a;
    bad.current[0] = 128;
    assert_eq!(
        r.process(1, &bad, &mut |e| out.accept(e)),
        Err(RenderError::Key)
    );
    assert_eq!(
        r.process(0, &a, &mut |e| out.accept(e)),
        Err(RenderError::Time)
    );
    assert_eq!(
        r.configure(
            1,
            RenderConfig {
                velocity: 0,
                ..RenderConfig::default()
            },
            &a,
            &mut |e| out.accept(e)
        ),
        Err(RenderError::Config)
    );
    assert_eq!(r.snapshot(), before);
    r.configure(
        20,
        RenderConfig {
            channel: 3,
            velocity: 77,
            ..RenderConfig::default()
        },
        &a,
        &mut |e| out.accept(e),
    )
    .unwrap();
    assert!(
        out.events[4..8]
            .iter()
            .all(|e| e.kind == NoteKind::Off && e.note.channel == 0 && e.sample == 20)
    );
    assert!(
        out.events[8..12]
            .iter()
            .all(|e| e.kind == NoteKind::On && e.note.channel == 3 && e.velocity == 77)
    );
    r.configure(
        21,
        RenderConfig {
            strum_ms: 250,
            ..r.config()
        },
        &a,
        &mut |e| out.accept(e),
    )
    .unwrap();
    let mut b = a;
    b.intent[1] = true;
    assert_eq!(
        r.process(u64::MAX, &b, &mut |e| out.accept(e)),
        Err(RenderError::Overflow)
    );
    assert_eq!(r.snapshot().status, RenderStatus::Fault);
    r.stop(22, &mut |e| out.accept(e)).unwrap();
    r.recover().unwrap();
}

#[test]
fn held_harmony_still_allows_articulation_and_initial_fanout() {
    use NoteKind::{Off, On};
    let mut engine = Engine::prepare(HarmonyConfig::default()).unwrap();
    let id = SourceId::new(1).unwrap();
    let mut cfg = engine.source(id);
    cfg.kind = PulseKind::Division {
        period: 16,
        phase: 0,
    };
    engine.configure_source(id, cfg).unwrap();
    engine.connect(Destination::Articulation, Some(id)).unwrap();
    let table =
        VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default()).unwrap();
    let mut voices = Voicing::new(table, 1).unwrap();
    let mut r = NoteRenderer::default();
    let mut out = Recorder::default();
    for t in 0..=16 {
        let f = engine.tick_next();
        if t == 16 {
            assert_eq!(f.decision.as_ref().unwrap().reason, Reason::GateHold);
        }
        voices.consume(&f).unwrap();
        if t == 0 {
            r.start(0, &voices.snapshot(), &mut |e| out.accept(e))
                .unwrap();
        } else {
            r.process(t * 12000, &voices.snapshot(), &mut |e| out.accept(e))
                .unwrap();
        }
    }
    assert_eq!(
        &out.events[out.events.len() - 8..],
        &[
            ev(192000, Off, 52),
            ev(192000, Off, 53),
            ev(192000, Off, 57),
            ev(192000, Off, 60),
            ev(192000, On, 52),
            ev(192000, On, 53),
            ev(192000, On, 57),
            ev(192000, On, 60)
        ]
    );
    assert_eq!(out.events.iter().filter(|e| e.sample == 0).count(), 4);
}

#[test]
fn unchanged_voice_retrigger_is_opt_in_and_expires_from_accepted_onset() {
    use NoteKind::{Off, On};
    let a = initial();
    for retrigger in [false, true] {
        let mut r = NoteRenderer::new(RenderConfig {
            retrigger,
            duration: Duration::Millis(1),
            detached_ms: 2,
            ..RenderConfig::default()
        })
        .unwrap();
        let mut out = Recorder::default();
        r.start(0, &a, &mut |e| out.accept(e)).unwrap();
        let mut b = a;
        b.intent[2] = true;
        r.process(10, &b, &mut |e| out.accept(e)).unwrap();
        r.flush_before(200, &mut |e| out.accept(e)).unwrap();
        let lane: Vec<_> = out
            .events
            .iter()
            .filter(|e| e.note == key(50))
            .copied()
            .collect();
        if retrigger {
            assert_eq!(
                lane,
                [
                    ev(0, On, 50),
                    ev(10, Off, 50),
                    ev(106, On, 50),
                    ev(154, Off, 50)
                ]
            );
        } else {
            assert_eq!(lane, [ev(0, On, 50), ev(48, Off, 50)]);
        }
    }
}

#[test]
fn render_is_partition_invariant_across_fractional_tempo_change() {
    fn run(size: usize) -> Vec<NoteEvent> {
        let mut e = Engine::prepare(HarmonyConfig::default()).unwrap();
        e.connect(Destination::Articulation, Some(SourceId::new(1).unwrap()))
            .unwrap();
        e.connect(Destination::Voice(0), Some(SourceId::new(2).unwrap()))
            .unwrap();
        let table =
            VoicingTable::prepare(e.space(), VoicingMode::Close, Register::default()).unwrap();
        let mut v = Voicing::new(table, 1).unwrap();
        let mut r = NoteRenderer::new(RenderConfig {
            duration: Duration::Millis(90),
            detached_ms: 3,
            strum_ms: 17,
            ..RenderConfig::default()
        })
        .unwrap();
        let mut out = Recorder::default();
        let mut pos = 0;
        while pos < 96000 {
            let boundary = if pos < 48000 { 48000 } else { 96000 };
            let frames = size.min(boundary - pos);
            let bpm = if pos < 48000 { 137. } else { 91. };
            let quarter = if pos < 48000 {
                pos as f64 * 137. / 2880000.
            } else {
                (48000. * 137. + (pos - 48000) as f64 * 91.) / 2880000.
            };
            let mut ticks = [ClockTick::default(); 32];
            let n = schedule_block(
                BlockTime {
                    start_quarter: quarter,
                    bpm,
                    sample_rate: 48000.,
                    frames,
                },
                &mut ticks,
            )
            .unwrap();
            for tick in &ticks[..n] {
                let frame = e.tick_next();
                assert_eq!(frame.subdivision, tick.subdivision);
                v.consume(&frame).unwrap();
                let t = (pos + tick.frame) as u64;
                if tick.subdivision == 0 {
                    r.start(t, &v.snapshot(), &mut |n| out.accept(n)).unwrap();
                } else {
                    r.process(t, &v.snapshot(), &mut |n| out.accept(n)).unwrap();
                }
            }
            pos += frames;
            r.flush_before(pos as u64, &mut |n| out.accept(n)).unwrap();
        }
        r.stop(96000, &mut |n| out.accept(n)).unwrap();
        out.events
    }
    let expected = run(1024);
    assert!(expected.len() > 20);
    for size in [1, 63, 256, 512, 1024] {
        assert_eq!(run(size), expected, "partition {size}");
    }
}

#[test]
fn obsolete_strum_and_release_do_not_reach_output() {
    use NoteKind::{Off, On};
    let a = initial();
    let mut r = NoteRenderer::new(RenderConfig {
        duration: Duration::Millis(10),
        strum_ms: 10,
        ..RenderConfig::default()
    })
    .unwrap();
    let mut out = Recorder::default();
    r.start(0, &a, &mut |e| out.accept(e)).unwrap();
    let b = changed(a, [52, 55, 59, 62], [false; 6]);
    r.process(100, &b, &mut |e| out.accept(e)).unwrap();
    r.flush_before(2021, &mut |e| out.accept(e)).unwrap();
    assert!(
        !out.events
            .iter()
            .any(|e| e.kind == On && [53, 57, 60].contains(&e.note.key))
    );
    assert!(out.events.contains(&ev(100, Off, 50)));
    assert!(out.events.contains(&ev(100, On, 52)));
    assert!(out.events.contains(&ev(580, Off, 52)));
    assert!(r.snapshot().owned.iter().all(Option::is_none));
}

#[test]
fn strum_preserves_common_aggregate_during_crossed_owner_transfer() {
    let mut a = initial();
    a.current = [64, 60, 67, 72];
    a.target = [60, 64, 67, 71];
    a.waiting = [true, true, false, true];
    let mut r = NoteRenderer::default();
    let mut out = Recorder::default();
    r.start(0, &a, &mut |e| out.accept(e)).unwrap();
    r.configure(
        100,
        RenderConfig {
            strum_ms: 10,
            ..r.config()
        },
        &a,
        &mut |e| out.accept(e),
    )
    .unwrap();
    let mut b = a;
    b.current = [60, 64, 67, 72];
    b.waiting = [false, false, false, true];
    b.intent[2] = true;
    b.intent[3] = true;
    r.process(100, &b, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.len(), 4);
    assert_eq!(
        r.snapshot().owned.map(|o| o.map(|o| o.note.key)),
        [Some(60), Some(64), Some(67), Some(72)]
    );
    assert!(r.snapshot().pending.iter().all(Option::is_none));
    r.flush_before(1000, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.len(), 4);
}

#[test]
fn strum_delays_new_keys_and_explicit_shared_retrigger_still_reattacks() {
    use NoteKind::{Off, On};
    let a = changed(initial(), [60, 60, 67, 72], [false; 6]);
    let mut r = NoteRenderer::new(RenderConfig {
        retrigger: true,
        ..RenderConfig::default()
    })
    .unwrap();
    let mut out = Recorder::default();
    r.start(0, &a, &mut |e| out.accept(e)).unwrap();
    let mut pulse = a;
    pulse.intent[2] = true;
    r.process(10, &pulse, &mut |e| out.accept(e)).unwrap();
    assert_eq!(&out.events[3..], &[ev(10, Off, 60), ev(10, On, 60)]);
    r.configure(
        100,
        RenderConfig {
            strum_ms: 10,
            ..r.config()
        },
        &pulse,
        &mut |e| out.accept(e),
    )
    .unwrap();
    let b = changed(pulse, [60, 65, 67, 72], [false; 6]);
    r.process(100, &b, &mut |e| out.accept(e)).unwrap();
    assert_eq!(r.snapshot().pending[1].unwrap().sample, 580);
    assert!(!out.events.contains(&ev(100, On, 65)));
    r.flush_before(581, &mut |e| out.accept(e)).unwrap();
    assert_eq!(out.events.last(), Some(&ev(580, On, 65)));
}
