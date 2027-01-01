//! The short transitions of dialogs, pages, selections and help messages.

use std::time::{Duration, Instant};

use iced::Animation;
use iced::animation::Easing;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

use super::{Dialog, Popup, Screen, SettingsPage, StatusPage};

const LASTS: Duration = Duration::from_millis(150);

/// Whether macOS is set to reduce motion. Call on the main thread.
pub fn is_reduced() -> bool {
    // SAFETY: this runs on the main thread. The shared workspace lives as long as the app, and
    // the property is a `BOOL`.
    unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        msg_send![workspace, accessibilityDisplayShouldReduceMotion]
    }
}

/// Everything whose change is animated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub dialog: Option<Dialog>,
    pub popup: Option<Popup>,
    pub screen: Screen,
    pub status_page: StatusPage,
    pub settings_page: SettingsPage,
}

/// Each animation runs from 0 to 1, except the selections, which hold the place in their list.
pub struct Motion {
    shown: Shown,
    /// The moment that is drawn.
    now: Instant,
    /// The dialog that is still on its way out.
    pub closing: Option<Dialog>,
    dialog: Animation<bool>,
    backdrop: Animation<bool>,
    popup: Animation<bool>,
    status: Animation<bool>,
    settings: Animation<bool>,
    screens: Animation<f32>,
    status_pages: Animation<f32>,
    settings_pages: Animation<f32>,
}

fn eased<T: iced::animation::Float + Copy + PartialEq>(from: T) -> Animation<T> {
    Animation::new(from)
        .duration(LASTS)
        .easing(Easing::EaseOutCubic)
}

impl Motion {
    /// Everything in its place.
    pub fn new(shown: Shown) -> Self {
        Self {
            shown,
            now: Instant::now(),
            closing: None,
            dialog: eased(shown.dialog.is_some()),
            backdrop: eased(shown.dialog.is_some()),
            popup: eased(true),
            status: eased(true),
            settings: eased(true),
            screens: eased(shown.screen as u8 as f32),
            status_pages: eased(shown.status_page as u8 as f32),
            settings_pages: eased(shown.settings_page as u8 as f32),
        }
    }

    /// Begins what has to move from what was shown before.
    pub fn follow(&mut self, shown: Shown, is_reduced: fn() -> bool, now: Instant) {
        if shown == self.shown {
            return;
        }
        if is_reduced() {
            *self = Self::new(shown);
            return;
        }
        let before = std::mem::replace(&mut self.shown, shown);
        self.now = now;
        let begin = || eased(false).go(true, now);
        if shown.dialog != before.dialog {
            self.closing = before.dialog.filter(|_| shown.dialog.is_none());
            self.backdrop.go_mut(shown.dialog.is_some(), now);
            if shown.dialog.is_some() {
                self.dialog = begin();
            } else {
                self.dialog.go_mut(false, now);
            }
        }
        if shown.popup.is_some() && shown.popup != before.popup {
            self.popup = begin();
        }
        if (shown.screen, shown.status_page) != (before.screen, before.status_page) {
            self.status = begin();
        }
        if shown.settings_page != before.settings_page && shown.dialog == before.dialog {
            self.settings = begin();
        }
        self.screens.go_mut(shown.screen as u8 as f32, now);
        self.status_pages
            .go_mut(shown.status_page as u8 as f32, now);
        self.settings_pages
            .go_mut(shown.settings_page as u8 as f32, now);
    }

    pub fn advance(&mut self, now: Instant) {
        // A frame can have been asked for before the newest transition began.
        self.now = self.now.max(now);
        if !self.dialog.is_animating(self.now) {
            self.closing = None;
        }
    }

    /// Whether a dialog is on its way in or out.
    pub fn is_dialog_moving(&self) -> bool {
        self.closing.is_some() || self.dialog.is_animating(self.now)
    }

    /// Whether another frame is needed. The last one draws everything in its place.
    pub fn is_moving(&self) -> bool {
        let switches = [&self.backdrop, &self.popup, &self.status, &self.settings];
        let places = [&self.screens, &self.status_pages, &self.settings_pages];
        self.is_dialog_moving()
            || switches.iter().any(|a| a.is_animating(self.now))
            || places.iter().any(|a| a.is_animating(self.now))
    }

    fn part(&self, animation: &Animation<bool>) -> f32 {
        animation.interpolate(0.0, 1.0, self.now)
    }

    fn place(&self, animation: &Animation<f32>) -> f32 {
        animation.interpolate_with(|place| place, self.now)
    }

    pub fn dialog(&self) -> f32 {
        self.part(&self.dialog)
    }

    pub fn backdrop(&self) -> f32 {
        self.part(&self.backdrop)
    }

    pub fn popup(&self) -> f32 {
        self.part(&self.popup)
    }

    pub fn status(&self) -> f32 {
        self.part(&self.status)
    }

    pub fn settings(&self) -> f32 {
        self.part(&self.settings)
    }

    pub fn screens(&self) -> f32 {
        self.place(&self.screens)
    }

    pub fn status_pages(&self) -> f32 {
        self.place(&self.status_pages)
    }

    pub fn settings_pages(&self) -> f32 {
        self.place(&self.settings_pages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Shown = Shown {
        dialog: None,
        popup: None,
        screen: Screen::Transcribe,
        status_page: StatusPage::Overall,
        settings_page: SettingsPage::General,
    };

    #[test]
    fn a_dialog_moves_in_and_out_and_then_rests() {
        let mut motion = Motion::new(START);
        assert!(!motion.is_moving());
        let start = Instant::now();
        let open = Shown {
            dialog: Some(Dialog::Settings),
            ..START
        };
        motion.follow(open, || false, start);
        assert!(motion.is_moving() && motion.dialog() < 0.1);
        motion.advance(start + LASTS / 2);
        assert!(motion.is_moving() && (0.1..1.0).contains(&motion.dialog()));
        motion.advance(start + LASTS * 2);
        assert!(!motion.is_moving());
        assert_eq!((motion.dialog(), motion.backdrop()), (1.0, 1.0));
        // Another dialog takes its place, and the backdrop stays.
        let start = start + LASTS * 2;
        let other = Shown {
            dialog: Some(Dialog::Setup),
            ..START
        };
        motion.follow(other, || false, start);
        assert!(motion.dialog() < 0.1 && motion.backdrop() == 1.0);
        assert!(motion.is_dialog_moving() && motion.closing.is_none());
        motion.advance(start + LASTS * 2);
        assert!(!motion.is_dialog_moving());
        let start = start + LASTS * 2;
        motion.follow(START, || false, start);
        assert_eq!(motion.closing, Some(Dialog::Setup));
        motion.advance(start + LASTS * 2);
        assert!(motion.closing.is_none() && !motion.is_moving());
        assert_eq!((motion.dialog(), motion.backdrop()), (0.0, 0.0));
    }

    #[test]
    fn a_selection_moves_to_its_new_place() {
        let mut motion = Motion::new(START);
        let start = Instant::now();
        let status = Shown {
            screen: Screen::Status,
            ..START
        };
        motion.follow(status, || false, start);
        motion.advance(start + LASTS / 2);
        assert!((0.1..1.0).contains(&motion.screens()));
        motion.advance(start + LASTS * 2);
        assert_eq!((motion.screens(), motion.status()), (1.0, 1.0));
    }

    #[test]
    fn nothing_moves_with_reduce_motion() {
        let mut motion = Motion::new(START);
        let everything = Shown {
            dialog: Some(Dialog::Settings),
            popup: Some(Popup::Layouts(iced::Rectangle::default())),
            screen: Screen::Status,
            status_page: StatusPage::Problems,
            settings_page: SettingsPage::Translate,
        };
        for shown in [everything, START] {
            motion.follow(shown, || true, Instant::now());
            assert!(!motion.is_moving() && motion.closing.is_none());
            assert_eq!(motion.screens(), shown.screen as u8 as f32);
            let is_open = f32::from(u8::from(shown.dialog.is_some()));
            assert_eq!((motion.dialog(), motion.popup()), (is_open, 1.0));
        }
    }
}
