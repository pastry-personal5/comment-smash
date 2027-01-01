//! Plays audio files with `AVAudioPlayer` of macOS, which converts their sample rate. The audio
//! library of the capture would try to change the rate of the output device instead.

use std::cell::RefCell;
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::Duration;

use objc2::rc::{Allocated, Retained, autoreleasepool};
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send, msg_send_id};

use crate::app::recordings::Player;

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}

#[derive(Default)]
pub struct MacPlayer(RefCell<Option<Retained<AnyObject>>>);

// SAFETY, for every message below: the object is an `AVAudioPlayer` that this value owns, and the
// types are those of its interface. Times are `double`.
impl Player for MacPlayer {
    fn open(&self, path: &Path) -> Option<Duration> {
        self.close();
        let path = CString::new(path.as_os_str().as_bytes()).ok()?;
        let player = autoreleasepool(|_| unsafe {
            let path: *mut AnyObject =
                msg_send![class!(NSString), stringWithUTF8String: path.as_ptr()];
            if path.is_null() {
                return None;
            }
            let address: *mut AnyObject = msg_send![class!(NSURL), fileURLWithPath: path];
            let error: *mut *mut AnyObject = std::ptr::null_mut();
            let player: Allocated<AnyObject> = msg_send_id![class!(AVAudioPlayer), alloc];
            let player: Option<Retained<AnyObject>> =
                msg_send_id![player, initWithContentsOfURL: address, error: error];
            player
        })?;
        let length: f64 = unsafe { msg_send![&player, duration] };
        *self.0.borrow_mut() = Some(player);
        Duration::try_from_secs_f64(length).ok()
    }

    fn play(&self) -> bool {
        let player = self.0.borrow();
        player.as_ref().is_some_and(|player| {
            let plays: Bool = unsafe { msg_send![player, play] };
            plays.as_bool()
        })
    }

    fn pause(&self) {
        if let Some(player) = &*self.0.borrow() {
            let () = unsafe { msg_send![player, pause] };
        }
    }

    fn seek(&self, to: Duration) {
        if let Some(player) = &*self.0.borrow() {
            let () = unsafe { msg_send![player, setCurrentTime: to.as_secs_f64()] };
        }
    }

    fn position(&self) -> Duration {
        let player = self.0.borrow();
        let at = player.as_ref().map_or(0.0, |player| {
            let at: f64 = unsafe { msg_send![player, currentTime] };
            at
        });
        Duration::try_from_secs_f64(at).unwrap_or_default()
    }

    fn is_playing(&self) -> bool {
        let player = self.0.borrow();
        player.as_ref().is_some_and(|player| {
            let plays: Bool = unsafe { msg_send![player, isPlaying] };
            plays.as_bool()
        })
    }

    fn close(&self) {
        if let Some(player) = self.0.borrow_mut().take() {
            let () = unsafe { msg_send![&player, stop] };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::pcm;
    use crate::adapters::recordings::tests::Folder;

    /// Plays nothing, because a test must not make a sound or need a device.
    #[test]
    fn opens_a_recording_and_moves_in_it() {
        let folder = Folder::new("player");
        let path = folder.0.join("골 1.wav");
        let player = MacPlayer::default();
        assert_eq!(player.open(&path), None);
        std::fs::write(&path, "not audio").unwrap();
        assert_eq!(player.open(&path), None);
        assert!(!player.is_playing() && !player.play());
        std::fs::write(&path, pcm::wav(&[0; 48_000])).unwrap();
        assert_eq!(player.open(&path), Some(Duration::from_secs(3)));
        assert_eq!(player.position(), Duration::ZERO);
        player.seek(Duration::from_secs(2));
        assert_eq!(player.position(), Duration::from_secs(2));
        player.close();
        assert_eq!(player.position(), Duration::ZERO);
    }
}
