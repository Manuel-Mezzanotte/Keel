//! One page of WebKit over Keel's window.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{
    ClassType as _, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
};
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage, NSView};
use objc2_foundation::{
    NSDictionary, NSError, NSPoint, NSRect, NSSize, NSString, NSURL, NSURLRequest,
};
use objc2_web_kit::{
    WKScriptMessage, WKScriptMessageHandler, WKSnapshotConfiguration, WKUserContentController,
    WKUserScript, WKUserScriptInjectionTime, WKWebView, WKWebViewConfiguration,
};

use crate::PageEvent;

/// Where what the page tells goes.
pub type Listener = Rc<dyn Fn(PageEvent)>;

struct HandlerIvars {
    listener: Listener,
}

define_class!(
    // What Keel's script in the page posts, to Keel.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KeelPageHandler"]
    #[ivars = HandlerIvars]
    struct Handler;

    unsafe impl NSObjectProtocol for Handler {}

    unsafe impl WKScriptMessageHandler for Handler {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn did_receive(&self, _controller: &WKUserContentController, message: &WKScriptMessage) {
            // SAFETY: the message WebKit passes, on the main thread.
            let body = unsafe { message.body() };
            let Some(text) = body.downcast_ref::<NSString>().map(|text| text.to_string()) else {
                return;
            };
            if let Some(event) = PageEvent::parse(&text) {
                (self.ivars().listener)(event);
            }
        }
    }
);

impl Handler {
    fn new(listener: Listener, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(HandlerIvars { listener });
        // SAFETY: NSObject's own init, on a new object.
        unsafe { msg_send![super(this), init] }
    }
}

/// A page inside the window's view, hidden until Keel places it.
pub struct WebView {
    view: Retained<WKWebView>,
    host: Retained<NSView>,
    /// Keel's script and its handler, taken away with the page.
    content: Retained<WKUserContentController>,
    _handler: Retained<Handler>,
    /// The last frame set, with the host's height it was computed for.
    frame: Cell<Option<[f64; 5]>>,
    visible: Cell<bool>,
}

impl WebView {
    /// A new, empty page inside `host`, the `NSView` of the window, with
    /// Keel's script, which tells `listener` what the page says. None off
    /// the main thread, as in the tests.
    pub fn new(host: NonNull<c_void>, listener: Listener) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        // SAFETY: the caller passes the window's live NSView; retaining it
        // keeps it valid for this page.
        let host = unsafe { Retained::retain(host.as_ptr().cast::<NSView>()) }?;
        let handler = Handler::new(listener, mtm);
        // SAFETY: a controller, a script, a configuration and a view made
        // on the main thread; the controller keeps the handler.
        let content = unsafe {
            let content = WKUserContentController::new(mtm);
            let script = WKUserScript::initWithSource_injectionTime_forMainFrameOnly(
                WKUserScript::alloc(mtm),
                &NSString::from_str(crate::PAGE_SCRIPT),
                WKUserScriptInjectionTime::AtDocumentStart,
                true,
            );
            content.addUserScript(&script);
            content.addScriptMessageHandler_name(
                ProtocolObject::from_ref(&*handler),
                &NSString::from_str(crate::HANDLER),
            );
            content
        };
        let view = unsafe {
            let config = WKWebViewConfiguration::new(mtm);
            config.setUserContentController(&content);
            let view: Retained<WKWebView> = msg_send![
                WKWebView::alloc(mtm),
                initWithFrame: NSRect::ZERO,
                configuration: &*config
            ];
            view
        };
        // SAFETY: plain properties of a live view, on the main thread.
        unsafe {
            // Safari's Web Inspector can open it, as from Safari's Develop menu.
            view.setInspectable(true);
            view.setAllowsBackForwardNavigationGestures(true);
            view.setHidden(true);
            host.addSubview(&view);
        }
        Some(Self {
            view,
            host,
            content,
            _handler: handler,
            frame: Cell::new(None),
            visible: Cell::new(false),
        })
    }

    /// Runs a script in the page, its answer left aside.
    pub fn evaluate(&self, script: &str) {
        // SAFETY: a script for a live view, on the main thread.
        unsafe {
            self.view
                .evaluateJavaScript_completionHandler(&NSString::from_str(script), None)
        };
    }

    /// "Pick an element": a click in the page chooses one, Esc stops.
    pub fn pick(&self, on: bool) {
        self.evaluate(&format!("window.__keel && window.__keel.pick({on})"));
    }

    pub fn load(&self, url: &str) {
        let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) else {
            return;
        };
        let request = NSURLRequest::requestWithURL(&url);
        // SAFETY: a request for a live view.
        unsafe { self.view.loadRequest(&request) };
    }

    pub fn reload(&self) {
        // SAFETY: as above, for each of these.
        unsafe { self.view.reload() };
    }

    pub fn stop(&self) {
        unsafe { self.view.stopLoading() };
    }

    pub fn go_back(&self) {
        unsafe { self.view.goBack() };
    }

    pub fn go_forward(&self) {
        unsafe { self.view.goForward() };
    }

    pub fn can_go_back(&self) -> bool {
        unsafe { self.view.canGoBack() }
    }

    pub fn can_go_forward(&self) -> bool {
        unsafe { self.view.canGoForward() }
    }

    pub fn is_loading(&self) -> bool {
        unsafe { self.view.isLoading() }
    }

    /// The address of the page shown now.
    pub fn url(&self) -> Option<String> {
        let url = unsafe { self.view.URL() }?;
        Some(url.absoluteString()?.to_string())
    }

    pub fn title(&self) -> Option<String> {
        let title = unsafe { self.view.title() }?.to_string();
        (!title.trim().is_empty()).then_some(title)
    }

    /// Places the page at `x, y` from the window's top left corner, in
    /// points, as GPUI measures; nothing when it is already there.
    pub fn set_frame(&self, x: f64, y: f64, width: f64, height: f64) {
        let host_height = self.host.bounds().size.height;
        let key = [x, y, width, height, host_height];
        if self.frame.get() == Some(key) {
            return;
        }
        self.frame.set(Some(key));
        let y = if self.host.isFlipped() {
            y
        } else {
            host_height - y - height
        };
        self.view
            .setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
    }

    /// Shows or hides the page: hidden while its tab is not in view, or
    /// while something of Keel's is drawn where it stands.
    pub fn set_visible(&self, visible: bool) {
        if self.visible.replace(visible) != visible {
            self.view.setHidden(!visible);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible.get()
    }

    /// The page takes the keyboard.
    pub fn focus(&self) {
        if let Some(window) = self.view.window() {
            window.makeFirstResponder(Some(&self.view));
        }
    }

    /// Whether the page has the keyboard.
    pub fn has_focus(&self) -> bool {
        let Some(window) = self.view.window() else {
            return false;
        };
        let Some(responder) = window.firstResponder() else {
            return false;
        };
        let responder: *const AnyObject = Retained::as_ptr(&responder).cast();
        // The view itself, or one inside it (WebKit's own).
        let mut view: Option<Retained<NSView>> = unsafe {
            let candidate: *mut NSView = responder as *mut NSView;
            let is_view: bool = msg_send![responder, isKindOfClass: NSView::class()];
            if is_view {
                Retained::retain(candidate)
            } else {
                None
            }
        };
        while let Some(current) = view {
            if Retained::as_ptr(&current).cast::<AnyObject>()
                == Retained::as_ptr(&self.view).cast::<AnyObject>()
            {
                return true;
            }
            // SAFETY: a live view of this window.
            view = unsafe { current.superview() };
        }
        false
    }

    /// Opens WebKit's inspector of the page (the same as Safari's).
    pub fn show_inspector(&self) {
        // SAFETY: `_inspector` is WebKit's own, answered by every WKWebView
        // of macOS since 10.11; `show` opens its window.
        let inspector: *mut AnyObject = unsafe { msg_send![&*self.view, _inspector] };
        if let Some(inspector) = unsafe { inspector.as_ref() } {
            let _: () = unsafe { msg_send![inspector, show] };
        }
    }

    /// A picture of the page as it is in view, as PNG, `width` points wide.
    pub fn snapshot(&self, width: f64, done: impl FnOnce(Option<Vec<u8>>) + 'static) {
        let Some(mtm) = MainThreadMarker::new() else {
            return done(None);
        };
        let configuration = unsafe { WKSnapshotConfiguration::new(mtm) };
        unsafe {
            configuration.setSnapshotWidth(Some(&objc2_foundation::NSNumber::new_f64(width)));
        }
        let done = RefCell::new(Some(done));
        let handler = RcBlock::new(move |image: *mut NSImage, _error: *mut NSError| {
            if let Some(done) = done.borrow_mut().take() {
                // SAFETY: WebKit passes the image alive, or null.
                done(unsafe { image.as_ref() }.and_then(png));
            }
        });
        unsafe {
            self.view
                .takeSnapshotWithConfiguration_completionHandler(Some(&configuration), &handler)
        };
    }
}

impl WebView {
    /// A picture of a part of the page, `[x, y, width, height]` in points
    /// from its top left corner, as PNG at its own size.
    pub fn snapshot_rect(&self, rect: [f64; 4], done: impl FnOnce(Option<Vec<u8>>) + 'static) {
        let Some(mtm) = MainThreadMarker::new() else {
            return done(None);
        };
        let [x, y, width, height] = rect;
        if width < 1. || height < 1. {
            return done(None);
        }
        let configuration = unsafe { WKSnapshotConfiguration::new(mtm) };
        unsafe {
            configuration.setRect(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
            configuration.setSnapshotWidth(Some(&objc2_foundation::NSNumber::new_f64(width)));
        }
        let done = RefCell::new(Some(done));
        let handler = RcBlock::new(move |image: *mut NSImage, _error: *mut NSError| {
            if let Some(done) = done.borrow_mut().take() {
                // SAFETY: WebKit passes the image alive, or null.
                done(unsafe { image.as_ref() }.and_then(png));
            }
        });
        unsafe {
            self.view
                .takeSnapshotWithConfiguration_completionHandler(Some(&configuration), &handler)
        };
    }
}

impl Drop for WebView {
    fn drop(&mut self) {
        // SAFETY: the controller of this page; its handler goes, and the
        // view with it.
        unsafe {
            self.content
                .removeScriptMessageHandlerForName(&NSString::from_str(crate::HANDLER))
        };
        self.view.removeFromSuperview();
    }
}

/// An image as PNG.
fn png(image: &NSImage) -> Option<Vec<u8>> {
    let tiff = image.TIFFRepresentation()?;
    let bitmap = NSBitmapImageRep::imageRepWithData(&tiff)?;
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(png.to_vec())
}
