//! Which part of the desktop is visible. Iced gives the size of a display, but not its place.

use iced::{Point, Rectangle, Size};
use objc2::encode::{Encode, Encoding};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

/// `NSRect`
#[repr(C)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

// SAFETY: four `f64` have the same layout as a point and a size of two each.
unsafe impl Encode for Rect {
    const ENCODING: Encoding = Encoding::Struct(
        "CGRect",
        &[
            Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]),
            Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]),
        ],
    );
}

/// Every display, the main one first, with the origin at its top left as Iced has it. Call on
/// the main thread.
pub fn all() -> Vec<Rectangle> {
    // SAFETY: this runs on the main thread. The array and its screens live as long as the
    // current autorelease pool, and are used only here. `frame` returns an `NSRect`.
    let frames: Vec<Rect> = unsafe {
        let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
        let count: usize = msg_send![screens, count];
        (0..count)
            .map(|index| {
                let screen: *mut AnyObject = msg_send![screens, objectAtIndex: index];
                msg_send![screen, frame]
            })
            .collect()
    };
    let main_height = frames.first().map_or(0.0, |main| main.height);
    let flipped = frames.iter().map(|frame| Rectangle {
        x: frame.x as f32,
        // AppKit measures up from the bottom of the main display.
        y: (main_height - frame.y - frame.height) as f32,
        width: frame.width as f32,
        height: frame.height as f32,
    });
    flipped.collect()
}

/// The saved place if the window's title bar can be reached there, or else the middle of the
/// main display.
pub fn reachable(saved: Point, size: Size, displays: &[Rectangle]) -> Point {
    let title_bar = Rectangle::new(saved, Size::new(size.width, 28.0));
    let is_reachable = displays.iter().any(|display| {
        display
            .intersection(&title_bar)
            .is_some_and(|seen| seen.width >= 80.0 && seen.height >= 20.0)
    });
    match displays.first() {
        Some(main) if !is_reachable => Point::new(
            main.x + ((main.width - size.width) / 2.0).max(0.0),
            main.y + ((main.height - size.height) / 2.0).max(0.0),
        ),
        _ => saved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_on_a_missing_display_moves_to_the_main_one() {
        let main = Rectangle::with_size(Size::new(1600.0, 1000.0));
        let left = Rectangle::new(Point::new(-1920.0, 0.0), Size::new(1920.0, 1080.0));
        let size = Size::new(600.0, 400.0);
        let saved = Point::new(-900.0, 100.0);
        assert_eq!(reachable(saved, size, &[main, left]), saved);
        let middle = Point::new(500.0, 300.0);
        assert_eq!(reachable(saved, size, &[main]), middle);
        // Only a corner shows, or the title bar is above the display.
        assert_eq!(reachable(Point::new(1590.0, 10.0), size, &[main]), middle);
        assert_eq!(reachable(Point::new(10.0, -100.0), size, &[main]), middle);
        let large = Size::new(3000.0, 2000.0);
        let far = Point::new(-3500.0, 100.0);
        assert_eq!(reachable(far, large, &[main]), Point::ORIGIN);
        assert_eq!(reachable(saved, size, &[]), saved);
    }
}
