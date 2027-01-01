//! Exercise the signed Notes product through the native CLAP ABI.
use clap_sys::{
    entry::clap_plugin_entry,
    events::*,
    ext::{audio_ports::*, note_ports::*, params::*, remote_controls::*},
    factory::plugin_factory::*,
    fixedpoint::{CLAP_BEATTIME_FACTOR, CLAP_SECTIME_FACTOR},
    host::clap_host,
    plugin::clap_plugin,
    process::*,
    version::*,
};
use libloading::Library;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    ptr::{null, null_mut},
};

extern "C" fn noop(_: *const clap_host) {}
extern "C" fn extension(_: *const clap_host, _: *const c_char) -> *const c_void {
    null()
}

#[derive(Clone, Copy)]
enum Input {
    Param(clap_event_param_value),
    Transport(clap_event_transport),
}
extern "C" fn input_size(p: *const clap_input_events) -> u32 {
    // SAFETY: the synchronous host call keeps the input slice alive.
    unsafe { (*p).ctx.cast::<Vec<Input>>().as_ref().unwrap().len() as u32 }
}
extern "C" fn input_get(p: *const clap_input_events, i: u32) -> *const clap_event_header {
    // SAFETY: the slice remains live throughout process.
    let events = unsafe { &*(*p).ctx.cast::<Vec<Input>>() };
    match events.get(i as usize) {
        Some(Input::Param(e)) => &e.header,
        Some(Input::Transport(e)) => &e.header,
        None => null(),
    }
}
struct Output {
    events: [Option<clap_event_note>; 64],
    len: usize,
    attempts: usize,
    reject: Option<usize>,
}
impl Default for Output {
    fn default() -> Self {
        Self {
            events: [None; 64],
            len: 0,
            attempts: 0,
            reject: None,
        }
    }
}
extern "C" fn output_push(p: *const clap_output_events, h: *const clap_event_header) -> bool {
    // SAFETY: host owns the output context; the plugin supplies a live event.
    let out = unsafe { &mut *(*p).ctx.cast::<Output>() };
    let index = out.attempts;
    out.attempts += 1;
    if out.reject == Some(index) || out.len == out.events.len() || h.is_null() {
        return false;
    }
    let header = unsafe { &*h };
    if header.space_id != CLAP_CORE_EVENT_SPACE_ID
        || !matches!(header.type_, CLAP_EVENT_NOTE_ON | CLAP_EVENT_NOTE_OFF)
        || header.size as usize != std::mem::size_of::<clap_event_note>()
    {
        return false;
    }
    out.events[out.len] = Some(unsafe { *h.cast::<clap_event_note>() });
    out.len += 1;
    true
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Note {
    sample: u64,
    on: bool,
    key: i16,
}
fn transport(time: u32, beat: f64, seconds: f64, bpm: f64, playing: bool) -> clap_event_transport {
    clap_event_transport {
        header: clap_event_header {
            size: std::mem::size_of::<clap_event_transport>() as u32,
            time,
            space_id: CLAP_CORE_EVENT_SPACE_ID,
            type_: CLAP_EVENT_TRANSPORT,
            flags: 0,
        },
        flags: CLAP_TRANSPORT_HAS_TEMPO
            | CLAP_TRANSPORT_HAS_BEATS_TIMELINE
            | CLAP_TRANSPORT_HAS_SECONDS_TIMELINE
            | if playing {
                CLAP_TRANSPORT_IS_PLAYING
            } else {
                0
            },
        song_pos_beats: (beat * CLAP_BEATTIME_FACTOR as f64).round() as i64,
        song_pos_seconds: (seconds * CLAP_SECTIME_FACTOR as f64).round() as i64,
        tempo: bpm,
        tempo_inc: 0.,
        loop_start_beats: 0,
        loop_end_beats: 0,
        loop_start_seconds: 0,
        loop_end_seconds: 0,
        bar_start: 0,
        bar_number: 0,
        tsig_num: 4,
        tsig_denom: 4,
    }
}
fn param(time: u32, id: u32, value: f64) -> Input {
    Input::Param(clap_event_param_value {
        header: clap_event_header {
            size: std::mem::size_of::<clap_event_param_value>() as u32,
            time,
            space_id: CLAP_CORE_EVENT_SPACE_ID,
            type_: CLAP_EVENT_PARAM_VALUE,
            flags: 0,
        },
        param_id: id,
        cookie: null_mut(),
        note_id: -1,
        port_index: -1,
        channel: -1,
        key: -1,
        value,
    })
}
struct Instance {
    p: *const clap_plugin,
    ids: [u32; 8],
}
impl Instance {
    // SAFETY: factory, host and library outlive the instance, and calls are synchronous.
    unsafe fn new(factory: &clap_plugin_factory, host: &clap_host) -> Self {
        unsafe {
            let desc = &*(factory.get_plugin_descriptor.unwrap())(factory, 0);
            assert_eq!(
                CStr::from_ptr(desc.id),
                c"org.music-comp.harmonic-grid.notes"
            );
            assert_eq!(CStr::from_ptr(desc.name), c"Harmonic Grid Notes");
            let features = desc.features;
            assert!(!features.is_null());
            let mut note_effect = false;
            let mut i = 0;
            while !(*features.add(i)).is_null() {
                note_effect |= CStr::from_ptr(*features.add(i)) == c"note-effect";
                i += 1;
            }
            assert!(note_effect);
            let p = (factory.create_plugin.unwrap())(factory, host, desc.id);
            assert!(!p.is_null() && ((*p).init.unwrap())(p));
            let ext = |id: &CStr| ((*p).get_extension.unwrap())(p, id.as_ptr());
            let audio = &*ext(CLAP_EXT_AUDIO_PORTS).cast::<clap_plugin_audio_ports>();
            assert_eq!((audio.count.unwrap())(p, true), 0);
            assert_eq!((audio.count.unwrap())(p, false), 0);
            let notes = &*ext(CLAP_EXT_NOTE_PORTS).cast::<clap_plugin_note_ports>();
            assert_eq!((notes.count.unwrap())(p, true), 0);
            assert_eq!((notes.count.unwrap())(p, false), 1);
            let mut info = std::mem::MaybeUninit::uninit();
            assert!((notes.get.unwrap())(p, 0, false, info.as_mut_ptr()));
            let info = info.assume_init();
            assert_ne!(info.supported_dialects & CLAP_NOTE_DIALECT_CLAP, 0);
            assert_eq!(info.preferred_dialect, CLAP_NOTE_DIALECT_CLAP);
            let params = &*ext(CLAP_EXT_PARAMS).cast::<clap_plugin_params>();
            assert_eq!((params.count.unwrap())(p), 8);
            let names = [
                "Arm",
                "Bypass",
                "Harmony source",
                "Articulation source",
                "Voice 1 source",
                "Voice 2 source",
                "Voice 3 source",
                "Voice 4 source",
            ];
            let defaults = [0., 0., 1., 2., 3., 0., 0., 0.];
            let mut ids = [0; 8];
            for i in 0..8 {
                let mut info = std::mem::MaybeUninit::<clap_param_info>::uninit();
                assert!((params.get_info.unwrap())(p, i as u32, info.as_mut_ptr()));
                let info = info.assume_init();
                assert_eq!(
                    CStr::from_ptr(info.name.as_ptr()).to_str().unwrap(),
                    names[i]
                );
                assert_eq!(
                    (info.min_value, info.max_value),
                    (0., if i < 2 { 1. } else { 6. })
                );
                assert!((info.default_value - defaults[i]).abs() < 1e-6);
                assert_eq!(info.flags & CLAP_PARAM_IS_BYPASS != 0, i == 1);
                ids[i] = info.id;
            }
            let remote = &*ext(CLAP_EXT_REMOTE_CONTROLS).cast::<clap_plugin_remote_controls>();
            assert_eq!((remote.count.unwrap())(p), 1);
            let mut page = std::mem::MaybeUninit::<clap_remote_controls_page>::uninit();
            assert!((remote.get.unwrap())(p, 0, page.as_mut_ptr()));
            let page = page.assume_init();
            assert_eq!(CStr::from_ptr(page.page_name.as_ptr()), c"Performance");
            assert_eq!(page.param_ids, ids);
            assert!(((*p).activate.unwrap())(p, 48000., 1, 8192));
            assert!(((*p).start_processing.unwrap())(p));
            Self { p, ids }
        }
    }
    fn process(
        &self,
        start: u64,
        frames: u32,
        tr: Option<clap_event_transport>,
        mut events: Vec<Input>,
        reject: Option<usize>,
        no_output: bool,
    ) -> Vec<Note> {
        let input = clap_input_events {
            ctx: (&raw mut events).cast(),
            size: Some(input_size),
            get: Some(input_get),
        };
        let mut out = Output {
            reject,
            ..Output::default()
        };
        let output = clap_output_events {
            ctx: (&raw mut out).cast(),
            try_push: Some(output_push),
        };
        let process = clap_process {
            steady_time: start as i64,
            frames_count: frames,
            transport: tr.as_ref().map_or(null(), |t| t),
            audio_inputs: null(),
            audio_outputs: null_mut(),
            audio_inputs_count: 0,
            audio_outputs_count: 0,
            in_events: &input,
            out_events: if no_output { null() } else { &output },
        };
        // SAFETY: all process pointers refer to live, correctly typed host data.
        assert_ne!(
            unsafe { ((*self.p).process.unwrap())(self.p, &process) },
            CLAP_PROCESS_ERROR
        );
        out.events[..out.len]
            .iter()
            .map(|e| {
                let e = e.unwrap();
                assert!(e.header.time < frames);
                assert_eq!((e.note_id, e.port_index, e.channel), (-1, 0, 0));
                let on = e.header.type_ == CLAP_EVENT_NOTE_ON;
                assert!((e.velocity - if on { 96. / 127. } else { 0. }).abs() < 1e-6);
                Note {
                    sample: start + u64::from(e.header.time),
                    on,
                    key: e.key,
                }
            })
            .collect()
    }
    fn reset(&self) {
        unsafe { ((*self.p).reset.unwrap())(self.p) }
    }
    fn close(self) {
        unsafe {
            ((*self.p).stop_processing.unwrap())(self.p);
            ((*self.p).deactivate.unwrap())(self.p);
            ((*self.p).destroy.unwrap())(self.p);
        }
    }
}

fn expected(sample: u64, on: bool, keys: &[i16]) -> Vec<Note> {
    keys.iter().map(|&key| Note { sample, on, key }).collect()
}
fn trace(instance: &Instance, size: u32, legato: bool) -> Vec<Note> {
    instance.reset();
    let mut result = Vec::new();
    let mut pos = 0u64;
    while pos < 120001 {
        let frames = u64::from(size).min(120001 - pos) as u32;
        let events = if pos == 0 {
            vec![
                param(0, instance.ids[0], 1.),
                param(0, instance.ids[3], if legato { 0. } else { 2. }),
            ]
        } else {
            vec![]
        };
        result.extend(instance.process(
            pos,
            frames,
            Some(transport(
                0,
                pos as f64 / 48000.,
                pos as f64 / 48000.,
                60.,
                true,
            )),
            events,
            None,
            false,
        ));
        pos += u64::from(frames);
    }
    let cleanup = instance.process(
        pos,
        1,
        Some(transport(
            0,
            pos as f64 / 48000.,
            pos as f64 / 48000.,
            60.,
            false,
        )),
        vec![],
        None,
        false,
    );
    assert_eq!(cleanup, expected(pos, false, &[52, 55, 57, 60]));
    result
}
fn expected_trace(legato: bool) -> Vec<Note> {
    let mut notes = expected(0, true, &[50, 53, 57, 60]);
    notes.extend(expected(96000, false, &[53]));
    notes.extend(expected(96000, true, &[55]));
    if !legato {
        notes.extend(expected(108000, false, &[50, 55, 57, 60]));
        notes.extend(expected(108000, true, &[50, 55, 57, 60]));
    }
    notes.extend(expected(120000, false, &[50]));
    notes.extend(expected(120000, true, &[52]));
    notes
}
fn route_and_tempo(instance: &Instance, tempo_change: bool) {
    instance.reset();
    let end = if tempo_change { 84001 } else { 120001 };
    let mut result = Vec::new();
    let mut pos = 0u64;
    while pos < end {
        let limit = if tempo_change && pos < 48000 {
            48000
        } else {
            end
        };
        let frames = (limit - pos).min(512) as u32;
        let (beat, bpm) = if tempo_change && pos >= 48000 {
            (1. + (pos - 48000) as f64 / 24000., 120.)
        } else {
            (pos as f64 / 48000., 60.)
        };
        let mut events = Vec::new();
        if pos == 0 {
            events.push(param(0, instance.ids[0], 1.));
            events.push(param(0, instance.ids[3], 2.));
        }
        if !tempo_change && pos <= 100000 && pos + u64::from(frames) > 100000 {
            events.push(param((100000 - pos) as u32, instance.ids[3], 0.));
        }
        result.extend(instance.process(
            pos,
            frames,
            Some(transport(0, beat, pos as f64 / 48000., bpm, true)),
            events,
            None,
            false,
        ));
        pos += u64::from(frames);
    }
    if tempo_change {
        let mut want = expected(0, true, &[50, 53, 57, 60]);
        want.extend(expected(72000, false, &[53]));
        want.extend(expected(72000, true, &[55]));
        want.extend(expected(78000, false, &[50, 55, 57, 60]));
        want.extend(expected(78000, true, &[50, 55, 57, 60]));
        want.extend(expected(84000, false, &[50]));
        want.extend(expected(84000, true, &[52]));
        assert_eq!(result, want);
    } else {
        assert_eq!(result, expected_trace(true));
    }
    let beat = if tempo_change {
        1. + (end - 48000) as f64 / 24000.
    } else {
        end as f64 / 48000.
    };
    let cleanup = instance.process(
        end,
        1,
        Some(transport(
            0,
            beat,
            end as f64 / 48000.,
            if tempo_change { 120. } else { 60. },
            false,
        )),
        vec![],
        None,
        false,
    );
    assert_eq!(cleanup, expected(end, false, &[52, 55, 57, 60]));
}
fn main() {
    let bundle = std::path::PathBuf::from(std::env::args_os().nth(1).expect("bundle path"))
        .canonicalize()
        .unwrap();
    let path = CString::new(bundle.as_os_str().as_encoded_bytes()).unwrap();
    let host = clap_host {
        clap_version: CLAP_VERSION,
        host_data: null_mut(),
        name: c"Notes checker".as_ptr(),
        vendor: c"Music Comp".as_ptr(),
        url: c"".as_ptr(),
        version: c"1".as_ptr(),
        get_extension: Some(extension),
        request_restart: Some(noop),
        request_process: Some(noop),
        request_callback: Some(noop),
    };
    // SAFETY: this checker loads only the local signed product. All ABI objects
    // and callback storage remain live until each instance is destroyed.
    unsafe {
        let lib = Library::new(bundle.join("Contents/MacOS/harmonic-grid-notes-clap")).unwrap();
        let entry = &**lib.get::<*const clap_plugin_entry>(b"clap_entry").unwrap();
        assert!(entry.init.unwrap()(path.as_ptr()));
        let factory = &*(entry.get_factory.unwrap()(CLAP_PLUGIN_FACTORY_ID.as_ptr())
            .cast::<clap_plugin_factory>());
        assert_eq!((factory.get_plugin_count.unwrap())(factory), 1);
        let a = Instance::new(factory, &host);
        let b = Instance::new(factory, &host);
        assert_ne!(a.p, b.p);
        assert!(
            a.process(0, 512, None, vec![param(0, a.ids[0], 1.)], None, false)
                .is_empty()
        );
        assert!(
            a.process(
                0,
                512,
                Some(transport(0, 0., 0., 60., false)),
                vec![param(0, a.ids[0], 0.)],
                None,
                false
            )
            .is_empty()
        );
        let initial = a.process(
            0,
            512,
            Some(transport(0, 0., 0., 60., true)),
            vec![param(13, a.ids[0], 1.)],
            None,
            false,
        );
        assert_eq!(
            initial,
            [50, 53, 57, 60].map(|key| Note {
                sample: 13,
                on: true,
                key
            })
        );
        assert!(
            b.process(
                0,
                512,
                Some(transport(0, 0., 0., 60., true)),
                vec![],
                None,
                false
            )
            .is_empty()
        );
        let stopped = a.process(
            512,
            512,
            Some(transport(0, 0., 0., 60., false)),
            vec![],
            None,
            false,
        );
        assert_eq!(
            stopped,
            [50, 53, 57, 60].map(|key| Note {
                sample: 512,
                on: false,
                key
            })
        );
        for legato in [false, true] {
            for size in [1, 63, 256, 512, 1024] {
                assert_eq!(
                    trace(&a, size, legato),
                    expected_trace(legato),
                    "partition {size}, legato {legato}"
                );
            }
        }
        route_and_tempo(&a, false);
        route_and_tempo(&a, true);
        a.reset();
        let mixed = a.process(
            0,
            512,
            Some(transport(0, 0., 0., 60., true)),
            vec![
                param(0, a.ids[3], 2.),
                Input::Transport(transport(128, 8., 8., 120., true)),
                param(256, a.ids[2], 1.),
            ],
            None,
            false,
        );
        let mut mixed_expected = expected(0, true, &[50, 53, 57, 60]);
        mixed_expected.extend(expected(128, false, &[50, 53, 57, 60]));
        mixed_expected.extend(expected(128, true, &[50, 53, 57, 60]));
        assert_eq!(mixed, mixed_expected);
        assert!(
            a.process(
                512,
                512,
                Some(transport(0, 8.016, 8.008, 120., true)),
                vec![],
                None,
                false
            )
            .is_empty(),
            "false transport discontinuity"
        );
        // Stop, seek, loop, bypass and reset each release before a fresh epoch.
        let off = |t| expected(t, false, &[50, 53, 57, 60]);
        let on = |t| expected(t, true, &[50, 53, 57, 60]);
        let mut seek = off(1024);
        seek.extend(on(1024));
        assert_eq!(
            a.process(
                1024,
                512,
                Some(transport(0, 20., 20., 60., true)),
                vec![],
                None,
                false
            ),
            seek
        );
        let mut lp = off(1536);
        lp.extend(on(1536));
        assert_eq!(
            a.process(
                1536,
                512,
                Some(transport(0, 0., 0., 60., true)),
                vec![],
                None,
                false
            ),
            lp
        );
        assert_eq!(
            a.process(
                2048,
                512,
                Some(transport(0, 512. / 48000., 512. / 48000., 60., true)),
                vec![param(17, a.ids[1], 1.)],
                None,
                false
            ),
            off(2065)
        );
        assert_eq!(
            a.process(
                2560,
                512,
                Some(transport(0, 1024. / 48000., 1024. / 48000., 60., true)),
                vec![param(0, a.ids[1], 0.)],
                None,
                false
            ),
            on(2560)
        );
        a.reset();
        let mut reset = off(3072);
        reset.extend(on(3072));
        assert_eq!(
            a.process(
                3072,
                512,
                Some(transport(0, 1536. / 48000., 1536. / 48000., 60., true)),
                vec![],
                None,
                false
            ),
            reset
        );
        assert_eq!(
            a.process(
                3584,
                512,
                Some(transport(0, 0., 0., 60., false)),
                vec![],
                None,
                false
            ),
            off(3584)
        );

        // Every partial on and off rejection retains exactly the accepted keys.
        for reject in 0..4 {
            a.reset();
            let partial = a.process(
                0,
                512,
                Some(transport(0, 0., 0., 60., true)),
                vec![param(0, a.ids[0], 1.)],
                Some(reject),
                false,
            );
            assert_eq!(partial, expected(0, true, &[50, 53, 57, 60][..reject]));
            let cleaned = a.process(
                512,
                512,
                Some(transport(0, 512. / 48000., 512. / 48000., 60., true)),
                vec![],
                None,
                false,
            );
            assert_eq!(cleaned, expected(512, false, &[50, 53, 57, 60][..reject]));
            assert!(
                a.process(
                    1024,
                    512,
                    Some(transport(0, 0., 0., 60., false)),
                    vec![param(0, a.ids[0], 0.)],
                    None,
                    false
                )
                .is_empty()
            );
            assert_eq!(
                a.process(
                    1536,
                    512,
                    Some(transport(0, 0., 0., 60., true)),
                    vec![param(0, a.ids[0], 1.)],
                    None,
                    false
                ),
                on(1536)
            );
            let stopped = a.process(
                2048,
                512,
                Some(transport(0, 0., 0., 60., false)),
                vec![],
                Some(reject),
                false,
            );
            let keys: Vec<_> = [50, 53, 57, 60]
                .into_iter()
                .enumerate()
                .filter_map(|(i, k)| (i != reject).then_some(k))
                .collect();
            assert_eq!(stopped, expected(2048, false, &keys));
            assert_eq!(
                a.process(
                    2560,
                    512,
                    Some(transport(0, 0., 0., 60., false)),
                    vec![],
                    None,
                    false
                ),
                expected(2560, false, &[[50, 53, 57, 60][reject]])
            );
        }
        assert!(
            a.process(
                0,
                512,
                Some(transport(0, 0., 0., 60., true)),
                vec![param(0, a.ids[0], 1.)],
                None,
                true
            )
            .is_empty()
        );
        assert!(
            a.process(
                512,
                512,
                Some(transport(0, 512. / 48000., 512. / 48000., 60., false)),
                vec![param(0, a.ids[0], 0.)],
                None,
                false
            )
            .is_empty()
        );

        // A fresh instance has exactly 64 starts, then remains safely exhausted.
        for i in 0..64u64 {
            b.reset();
            let mut want = if i == 0 { Vec::new() } else { off(i * 512) };
            want.extend(on(i * 512));
            assert_eq!(
                b.process(
                    i * 512,
                    512,
                    Some(transport(
                        0,
                        i as f64 * 512. / 48000.,
                        i as f64 * 512. / 48000.,
                        60.,
                        true
                    )),
                    vec![param(0, b.ids[0], 1.)],
                    None,
                    false
                ),
                want,
                "cold start {i}"
            );
        }
        b.reset();
        assert_eq!(
            b.process(
                32768,
                512,
                Some(transport(0, 0., 0., 60., true)),
                vec![],
                None,
                false
            ),
            off(32768)
        );
        assert!(
            b.process(
                33280,
                512,
                Some(transport(0, 512. / 48000., 512. / 48000., 60., true)),
                vec![],
                None,
                false
            )
            .is_empty()
        );
        a.close();
        b.close();
        entry.deinit.unwrap()();
    }
    println!(
        "Notes ABI metadata, 10 partition traces, mixed transport, lifecycle, 8 rejection positions and 64-start exhaustion passed"
    );
}
