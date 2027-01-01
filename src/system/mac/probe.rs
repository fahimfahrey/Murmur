//! Exercise the production writer against a separate disposable Cocoa editor.
//! The only possible target PID is the child created here. Never read other editors.
use super::{every, write};
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSTextView, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, ns_string};
use std::{
    process::Command,
    thread,
    time::{Duration, Instant},
};
const ONE: &str = "Murmur ";
const TWO: &str = "123";
pub fn editor() {
    let mtm = MainThreadMarker::new().unwrap();
    let application = NSApplication::sharedApplication(mtm);
    application.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let area = NSRect::new(NSPoint::new(0., 0.), NSSize::new(420., 90.));
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            area,
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    window.setTitle(ns_string!("Murmur · External typing check"));
    let text = NSTextView::initWithFrame(NSTextView::alloc(mtm), area);
    window.setContentView(Some(&text));
    window.center();
    window.makeKeyAndOrderFront(None);
    window.makeFirstResponder(Some(&text));
    #[allow(deprecated)]
    application.activateIgnoringOtherApps(true);
    let started = Instant::now();
    let first = std::cell::Cell::new(false);
    let _timer = every(0.05, move || {
        let got = text.string().to_string();
        if got == ONE {
            first.set(true)
        }
        if first.get() && got == format!("{ONE}{TWO}") {
            std::process::exit(0)
        }
        if started.elapsed() > Duration::from_secs(6) {
            std::process::exit(2)
        }
    });
    application.run()
}
pub fn run() -> &'static str {
    if !write::allowed() {
        return "Allow Accessibility first, then run the typing check.";
    }
    let Ok(exe) = std::env::current_exe() else {
        return "Cannot locate Murmur.";
    };
    let Ok(mut child) = Command::new(exe).arg("--murmur-editor-fixture").spawn() else {
        return "Could not open the test editor.";
    };
    let pid = child.id() as i32;
    let writer = write::Writer::new();
    thread::sleep(Duration::from_millis(1150));
    if !matches!(child.try_wait(), Ok(None)) {
        return "Test editor closed early.";
    }
    writer.start(pid);
    writer.write(pid, ONE.into());
    thread::sleep(Duration::from_millis(700));
    writer.write(pid, TWO.into());
    writer.finish();
    let passed = child.wait().is_ok_and(|status| status.success());
    if passed {
        "Passed · both updates arrived in the test editor."
    } else {
        writer
            .failure()
            .unwrap_or("No confirmed insertion. Keep the test window focused.")
    }
}
