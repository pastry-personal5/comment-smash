//! Whether macOS is set to reduce motion.

use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

/// Call on the main thread.
pub fn is_reduced() -> bool {
    // SAFETY: this runs on the main thread. The shared workspace lives as long as the app, and
    // the property is a `BOOL`.
    unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        msg_send![workspace, accessibilityDisplayShouldReduceMotion]
    }
}
