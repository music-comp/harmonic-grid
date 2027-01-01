//! Native Cocoa lifecycle witness shared by the product checkers.
use clap_sys::{ext::gui::*, plugin::clap_plugin};
use std::{
    ffi::CString,
    sync::atomic::{AtomicUsize, Ordering},
};

pub fn check_editors(
    plugins: [&clap_plugin; 2],
    mode: &str,
    resize_requests: &AtomicUsize,
    mut during: impl FnMut(usize),
) {
    use objc2::{
        MainThreadMarker, MainThreadOnly,
        rc::Retained,
        runtime::{AnyObject, ClassBuilder},
    };
    use objc2_app_kit::{NSBackingStoreType, NSWindow, NSWindowStyleMask};
    use objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize};

    let mtm = MainThreadMarker::new().unwrap();
    let pump =
        || NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.12));
    // SAFETY: The caller keeps both initialized plug-ins and their loaded image alive.
    // Each Cocoa parent lives on the main thread until after gui.destroy.
    unsafe {
        let editors = plugins.map(|plugin| {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0., 0.), NSSize::new(1120., 720.)),
                NSWindowStyleMask::empty(),
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            let gui = plugin.get_extension.unwrap()(plugin, CLAP_EXT_GUI.as_ptr())
                .cast::<clap_plugin_gui>()
                .as_ref()
                .unwrap();
            (plugin, gui, window)
        });
        for cycle in 0..2 {
            for (i, &(plugin, gui, ref window)) in editors.iter().enumerate() {
                let view = window.contentView().unwrap();
                let parent = clap_window {
                    api: CLAP_WINDOW_API_COCOA.as_ptr(),
                    specific: clap_window_handle {
                        cocoa: Retained::as_ptr(&view).cast_mut().cast(),
                    },
                };
                assert!(gui.create.unwrap()(plugin, parent.api, false));
                let (mut width, mut height) = (0, 0);
                assert!(gui.get_size.unwrap()(plugin, &mut width, &mut height));
                assert_eq!((width, height), (1120, 720));
                assert!(gui.set_parent.unwrap()(plugin, &parent));
                assert!(gui.show.unwrap()(plugin));
                pump();
                during(i);
                pump();
                assert_eq!(view.subviews().count(), 1);
                let child = view.subviews().objectAtIndex(0);
                // Reproduce a host adding a runtime subclass. The old baseview hitTest:
                // re-entered itself when it looked up the superclass dynamically.
                // The temporary subclass adds no methods or ivars. Restore the original
                // class before releasing the child or dispatching another event.
                let name = CString::new(format!("HarmonicGridProbe{cycle}_{i}")).unwrap();
                let subclass = ClassBuilder::new(&name, child.class()).unwrap().register();
                let old = AnyObject::set_class(&child, subclass);
                let hit = child.hitTest(NSPoint::new(560., 360.));
                {
                    use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
                    use objc2_foundation::NSString;
                    let chars = NSString::from_str("a");
                    for (kind, flags, code) in [
                        (NSEventType::KeyDown, NSEventModifierFlags::empty(), 0),
                        (NSEventType::KeyUp, NSEventModifierFlags::empty(), 0),
                        (NSEventType::FlagsChanged, NSEventModifierFlags::Shift, 0x38),
                        (
                            NSEventType::FlagsChanged,
                            NSEventModifierFlags::empty(),
                            0x38,
                        ),
                    ] {
                        let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(kind, NSPoint::new(0.,0.), flags, 0., window.windowNumber(), None, &chars, &chars, false, code).unwrap();
                        eprintln!("Subclass keyboard witness: dispatch {kind:?} flags={flags:?}");
                        match kind {
                            NSEventType::KeyDown => child.keyDown(&event),
                            NSEventType::KeyUp => child.keyUp(&event),
                            _ => child.flagsChanged(&event),
                        }
                        eprintln!("Subclass keyboard witness: returned");
                    }
                }
                let keep_installed = mode == "--keep-installed";
                let keep_registered = mode == "--keep-registered";
                if !keep_installed {
                    AnyObject::set_class(&child, old);
                }
                if !keep_installed && !keep_registered {
                    objc2::ffi::objc_disposeClassPair(subclass as *const _ as *mut _);
                }
                eprintln!(
                    "Subclass witness: installed={keep_installed}, registered={keep_registered}, about to release view"
                );
                assert!(hit.is_some());
                assert_eq!(
                    resize_requests.load(Ordering::Relaxed),
                    0,
                    "fixed editor requested a parent resize"
                );
            }
            for &(plugin, gui, ref window) in &editors {
                assert!(gui.hide.unwrap()(plugin));
                gui.destroy.unwrap()(plugin);
                pump();
                assert_eq!(window.contentView().unwrap().subviews().count(), 0);
            }
        }
    }
    println!("Cocoa passed: two editors, host subclass hit testing, hide, destroy and reopen");
}
