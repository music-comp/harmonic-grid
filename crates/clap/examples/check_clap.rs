//! Smoke-test the signed macOS bundle through its exported CLAP ABI.
//! Pass --gui after the bundle path to exercise embedded views in a macOS session.
use clap_sys::{
    audio_buffer::clap_audio_buffer, entry::clap_plugin_entry, events::*, ext::gui::*,
    factory::plugin_factory::*, host::clap_host, plugin::clap_plugin, process::*, version::*,
};
use libloading::Library;
use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(target_os = "macos")]
#[path = "support/editor_probe.rs"]
mod editor_probe;

static RESIZE_REQUESTS: AtomicUsize = AtomicUsize::new(0);

extern "C" fn noop(_: *const clap_host) {}
extern "C" fn decline(_: *const clap_host) -> bool {
    false
}
extern "C" fn resize(_: *const clap_host, w: u32, h: u32) -> bool {
    RESIZE_REQUESTS.fetch_add(1, Ordering::Relaxed);
    (w, h) == (1120, 720)
}
extern "C" fn closed(_: *const clap_host, _: bool) {}
extern "C" fn host_extension(_: *const clap_host, id: *const c_char) -> *const c_void {
    static GUI: clap_host_gui = clap_host_gui {
        resize_hints_changed: Some(noop),
        request_resize: Some(resize),
        request_show: Some(decline),
        request_hide: Some(decline),
        closed: Some(closed),
    };
    // SAFETY: CLAP extension IDs are NUL-terminated for the duration of this call.
    if !id.is_null() && unsafe { CStr::from_ptr(id) } == CLAP_EXT_GUI {
        (&raw const GUI).cast()
    } else {
        null()
    }
}
extern "C" fn size(_: *const clap_input_events) -> u32 {
    0
}
extern "C" fn get(_: *const clap_input_events, _: u32) -> *const clap_event_header {
    null()
}
extern "C" fn push(_: *const clap_output_events, _: *const clap_event_header) -> bool {
    false
}

fn main() {
    #[cfg(target_os = "macos")]
    let gui = std::env::args_os().nth(2).as_deref() == Some(std::ffi::OsStr::new("--gui"));
    #[cfg(target_os = "macos")]
    let app = gui.then(|| {
        objc2_app_kit::NSApplication::sharedApplication(objc2::MainThreadMarker::new().unwrap())
    });
    let bundle =
        std::path::PathBuf::from(std::env::args_os().nth(1).expect("Expected bundle path"))
            .canonicalize()
            .unwrap();
    let path = CString::new(bundle.as_os_str().as_encoded_bytes()).unwrap();
    let host = clap_host {
        clap_version: CLAP_VERSION,
        host_data: null_mut(),
        name: c"Harmonic Grid check".as_ptr(),
        vendor: c"Music Comp".as_ptr(),
        url: c"https://github.com/music-comp/harmonic-grid".as_ptr(),
        version: c"1".as_ptr(),
        get_extension: Some(host_extension),
        request_restart: Some(noop),
        request_process: Some(noop),
        request_callback: Some(noop),
    };
    // SAFETY: load only our local build. Host data, strings and library live until both
    // instances have been destroyed. All callbacks are synchronous on this test thread.
    unsafe {
        let lib = Library::new(bundle.join("Contents/MacOS/harmonic-grid-clap")).unwrap();
        let entry = &**lib.get::<*const clap_plugin_entry>(b"clap_entry").unwrap();
        assert!(clap_version_is_compatible(entry.clap_version));
        assert!(entry.init.unwrap()(path.as_ptr()));
        let factory = entry.get_factory.unwrap()(CLAP_PLUGIN_FACTORY_ID.as_ptr())
            .cast::<clap_plugin_factory>()
            .as_ref()
            .unwrap();
        assert_eq!(factory.get_plugin_count.unwrap()(factory), 1);
        let desc = factory.get_plugin_descriptor.unwrap()(factory, 0)
            .as_ref()
            .unwrap();
        assert_eq!(
            CStr::from_ptr(desc.id),
            c"org.music-comp.harmonic-grid.preview"
        );
        assert_eq!(CStr::from_ptr(desc.name), c"Harmonic Grid");
        let instances = [0, 1].map(|_| {
            let plugin = factory.create_plugin.unwrap()(factory, &host, desc.id)
                .as_ref()
                .unwrap();
            assert!(plugin.init.unwrap()(plugin));
            let gui = plugin.get_extension.unwrap()(plugin, CLAP_EXT_GUI.as_ptr())
                .cast::<clap_plugin_gui>()
                .as_ref()
                .unwrap();
            assert!(gui.is_api_supported.unwrap()(
                plugin,
                CLAP_WINDOW_API_COCOA.as_ptr(),
                false
            ));
            plugin
        });
        assert_ne!(instances[0].plugin_data, instances[1].plugin_data);
        #[cfg(target_os = "macos")]
        if app.is_some() {
            let mode = if std::env::args().any(|s| s == "--keep-installed") {
                "--keep-installed"
            } else if std::env::args().any(|s| s == "--keep-registered") {
                "--keep-registered"
            } else {
                "normal"
            };
            objc2::rc::autoreleasepool(|_| {
                editor_probe::check_editors(instances, mode, &RESIZE_REQUESTS, |_| {})
            });
        }
        for plugin in instances {
            assert!(plugin.activate.unwrap()(plugin, 48000., 1, 512));
            assert!(plugin.start_processing.unwrap()(plugin));
            for frames in [1, 63, 256, 512] {
                check_audio(plugin, frames, false);
                check_audio(plugin, frames, true);
            }
            plugin.stop_processing.unwrap()(plugin);
            plugin.deactivate.unwrap()(plugin);
            plugin.destroy.unwrap()(plugin);
        }
        entry.deinit.unwrap()();
        // Cocoa may still have autoreleased objects with code in this image until exit.
        #[cfg(target_os = "macos")]
        if app.is_some() {
            std::mem::forget(lib);
        }
    }
    println!("CLAP passed: two instances, Cocoa support, stereo in-place and separate buffers");
}

fn check_audio(plugin: &clap_plugin, frames: usize, in_place: bool) {
    let samples: [[f32; 512]; 2] =
        std::array::from_fn(|ch| std::array::from_fn(|i| (i + 1) as f32 * [0.001, -0.0015][ch]));
    let mut source = samples;
    let mut dest = [[f32::NAN; 512]; 2];
    let mut input = source.each_mut().map(|channel| channel.as_mut_ptr());
    let mut output = dest.each_mut().map(|channel| channel.as_mut_ptr());
    let audio_in = clap_audio_buffer {
        data32: input.as_mut_ptr(),
        data64: null_mut(),
        channel_count: 2,
        latency: 0,
        constant_mask: 0,
    };
    let mut audio_out = clap_audio_buffer {
        data32: if in_place {
            input.as_mut_ptr()
        } else {
            output.as_mut_ptr()
        },
        ..audio_in
    };
    let events = clap_input_events {
        ctx: null_mut(),
        size: Some(size),
        get: Some(get),
    };
    let sink = clap_output_events {
        ctx: null_mut(),
        try_push: Some(push),
    };
    let process = clap_process {
        steady_time: -1,
        frames_count: frames as u32,
        transport: null(),
        audio_inputs: &audio_in,
        audio_outputs: &mut audio_out,
        audio_inputs_count: 1,
        audio_outputs_count: 1,
        in_events: &events,
        out_events: &sink,
    };
    // SAFETY: the activated instance processes at most 512 samples synchronously.
    // Both channel arrays and the empty event queues outlive the call.
    let status = unsafe { plugin.process.unwrap()(plugin, &process) };
    assert_ne!(status, CLAP_PROCESS_ERROR);
    let result = if in_place { source } else { dest };
    for ch in 0..2 {
        assert_eq!(&result[ch][..frames], &samples[ch][..frames]);
    }
}
