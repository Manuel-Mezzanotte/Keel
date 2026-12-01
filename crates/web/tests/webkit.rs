//! The page in a real WebKit: what its console says, the errors it does
//! not catch and a picked element reach Keel, and a picture of the element
//! alone is taken. It opens a window of macOS, out of sight, so it runs
//! only when asked: `KEEL_WEBKIT_TEST=1 cargo test -p web --test webkit`.

#[cfg(target_os = "macos")]
fn main() {
    use std::cell::RefCell;
    use std::ptr::NonNull;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use objc2::{MainThreadMarker, MainThreadOnly as _};
    use objc2_app_kit::{NSApplication, NSBackingStoreType, NSWindow, NSWindowStyleMask};
    use objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize};
    use web::{Level, PageEvent};

    if std::env::var_os("KEEL_WEBKIT_TEST").is_none() {
        println!("skipped: KEEL_WEBKIT_TEST=1 opens a window of macOS");
        return;
    }
    let mtm = MainThreadMarker::new().expect("the main thread");
    let _app = NSApplication::sharedApplication(mtm);
    // SAFETY: a window made on the main thread, never shown.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0., 0.), NSSize::new(800., 600.)),
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    let host = window.contentView().expect("a content view");
    let events: Rc<RefCell<Vec<PageEvent>>> = Rc::default();
    let seen = events.clone();
    let view = web::WebView::new(
        NonNull::from(&*host).cast(),
        Rc::new(move |event| seen.borrow_mut().push(event)),
    )
    .expect("a page");
    view.set_frame(0., 0., 800., 600.);
    view.set_visible(true);
    let page = r#"<html><body style="margin:0">
        <button id="go" class="primary big" style="color: rgb(255, 0, 0); padding: 4px 8px">Go</button>
        <script>
          console.log("ciao", { a: 1 });
          console.warn("attenti");
          setTimeout(() => { throw new Error("boom"); }, 0);
        </script></body></html>"#;
    let encoded: String = page
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    view.load(&format!("data:text/html;charset=utf-8,{encoded}"));
    let run_until = |what: &str, done: &dyn Fn(&[PageEvent]) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !done(&events.borrow()) {
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}: {:?}",
                events.borrow()
            );
            NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.05));
        }
    };

    // The console and an error not caught.
    run_until("the console", &|events| {
        events.iter().any(|event| {
            matches!(
                event,
                PageEvent::Console {
                    level: Level::Error,
                    ..
                }
            )
        })
    });
    let said: Vec<(Level, String)> = events
        .borrow()
        .iter()
        .filter_map(|event| match event {
            PageEvent::Console { level, text, .. } => Some((*level, text.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(said[0], (Level::Log, r#"ciao {"a":1}"#.to_owned()));
    assert_eq!(said[1], (Level::Warning, "attenti".to_owned()));
    // The error with its message, and where it was thrown.
    assert!(said[2].1.starts_with("Error: boom"), "{}", said[2].1);
    println!("console: {said:?}");

    // A pick: a click chooses the button, and picking ends.
    events.borrow_mut().clear();
    view.pick(true);
    view.evaluate(
        "const go = document.getElementById('go');\
         go.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));\
         go.dispatchEvent(new MouseEvent('click', { bubbles: true }));",
    );
    run_until("the pick", &|events| events.contains(&PageEvent::PickEnd));
    let picked = events
        .borrow()
        .iter()
        .find_map(|event| match event {
            PageEvent::Pick {
                selector,
                html,
                css,
                rect,
                more,
            } => Some((selector.clone(), html.clone(), css.clone(), *rect, *more)),
            _ => None,
        })
        .expect("a picked element");
    println!("picked: {picked:?}");
    assert_eq!(picked.0, "#go");
    assert!(picked.1.starts_with("<button id=\"go\""), "{}", picked.1);
    assert!(picked.2.contains("color: rgb(255, 0, 0);"), "{}", picked.2);
    assert!(picked.2.contains("padding: 4px 8px;"), "{}", picked.2);
    // Not what only a flex box uses, on a button that is not one.
    assert!(!picked.2.contains("flex-direction"), "{}", picked.2);
    assert!(!picked.4);
    assert!(picked.3[2] > 10. && picked.3[3] > 10., "{:?}", picked.3);

    // A picture of the button alone.
    let picture: Rc<RefCell<Option<Option<Vec<u8>>>>> = Rc::default();
    let taken = picture.clone();
    view.snapshot_rect(picked.3, move |png| *taken.borrow_mut() = Some(png));
    let deadline = Instant::now() + Duration::from_secs(15);
    while picture.borrow().is_none() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for the picture"
        );
        NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.05));
    }
    let png = picture.borrow_mut().take().flatten().expect("a picture");
    assert!(png.starts_with(b"\x89PNG"), "a PNG");
    println!("picture: {} bytes", png.len());

    // ⌘⇧S in the page starts picking; with Shift it goes on; Esc ends it.
    events.borrow_mut().clear();
    view.evaluate(
        "document.dispatchEvent(new KeyboardEvent('keydown', { key: 'S', metaKey: true, shiftKey: true, bubbles: true }));\
         const again = document.getElementById('go');\
         again.dispatchEvent(new MouseEvent('click', { bubbles: true, shiftKey: true }));\
         document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));",
    );
    run_until("Esc", &|events| events.contains(&PageEvent::PickEnd));
    let kinds: Vec<&str> = events
        .borrow()
        .iter()
        .map(|event| match event {
            PageEvent::PickStart => "start",
            PageEvent::Pick { more: true, .. } => "pick-more",
            PageEvent::Pick { .. } => "pick",
            PageEvent::PickEnd => "end",
            PageEvent::Console { .. } => "console",
        })
        .collect();
    assert_eq!(kinds, ["start", "pick-more", "end"]);
    println!("ok");
}

#[cfg(not(target_os = "macos"))]
fn main() {}
