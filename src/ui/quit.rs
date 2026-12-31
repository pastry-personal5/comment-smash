//! Asks before quitting when macOS wants to quit the app: ⌘Q, the menu, the Dock or logging out.
//!
//! Iced's window library has no event for this, so the app adds the missing answer,
//! `applicationShouldTerminate:`, to that library's application delegate.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use iced::futures::Stream;
use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{class, ffi, msg_send, sel};

static MUST_ASK: AtomicBool = AtomicBool::new(false);
static BEFORE_QUIT: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
static REQUESTS: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

/// Sets whether the next attempt to quit is held back and reported by [`requests`].
pub fn set_question(must_ask: bool) {
    MUST_ASK.store(must_ask, Ordering::Relaxed);
}

/// Sets what to do just before macOS may end the app, because `main` might not run again.
pub fn set_before_quit(action: impl Fn() + Send + Sync + 'static) {
    let _ = BEFORE_QUIT.set(Box::new(action));
}

/// One item for each attempt to quit that was held back.
pub fn requests() -> impl Stream<Item = ()> {
    let (sender, receiver): (_, UnboundedReceiver<()>) = unbounded();
    if let Ok(mut requests) = REQUESTS.lock() {
        *requests = Some(sender);
    }
    receiver
}

/// `NSApplicationTerminateReply`
const CANCEL: usize = 0;
const NOW: usize = 1;

extern "C" fn should_terminate(_: *mut AnyObject, _: Sel, _: *mut AnyObject) -> usize {
    let asked = MUST_ASK.load(Ordering::Relaxed)
        && REQUESTS.lock().is_ok_and(|requests| {
            requests
                .as_ref()
                .is_some_and(|sender| sender.unbounded_send(()).is_ok())
        });
    if asked {
        return CANCEL;
    }
    if let Some(action) = BEFORE_QUIT.get() {
        action();
    }
    NOW
}

/// Call on the main thread, once the first window is open.
pub fn install() {
    type Implementation = extern "C" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize;
    // SAFETY: this runs on the main thread after launch, so the application and its delegate
    // exist. The function matches the type string: an unsigned integer from self, the selector
    // and the sender. Adding a method the class already has does nothing.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let delegate: *mut AnyObject = msg_send![app, delegate];
        let Some(delegate_class) = delegate.as_ref().map(AnyObject::class) else {
            return;
        };
        ffi::class_addMethod(
            std::ptr::from_ref::<AnyClass>(delegate_class)
                .cast_mut()
                .cast(),
            sel!(applicationShouldTerminate:).as_ptr(),
            Some(std::mem::transmute::<Implementation, unsafe extern "C" fn()>(should_terminate)),
            c"Q@:@".as_ptr(),
        );
        // AppKit may remember which methods a delegate has, so set it again.
        let _: () = msg_send![app, setDelegate: std::ptr::null_mut::<AnyObject>()];
        let _: () = msg_send![app, setDelegate: delegate];
    }
}
