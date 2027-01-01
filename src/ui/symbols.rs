//! SF Symbols as bitmaps. macOS draws them while the app runs, because Apple's terms do not allow
//! its symbols in this repository.

use iced::widget::{image, text};
use iced::{Color, Element};
use objc2::encode::{Encode, Encoding};
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use std::ffi::{CStr, c_char};

use super::style::{self, Display};

/// In points.
const SIZE: f32 = 18.0;

#[derive(Debug, Clone, Copy)]
pub enum Symbol {
    Transcribe,
    Status,
    Settings,
    Resize,
    Copy,
    Copied,
    Recordings,
}

/// Each symbol in the text color, or `None` if this macOS does not have it. Kept, because Iced
/// takes every new handle for another picture.
pub struct Symbols([Option<image::Handle>; 7]);

impl Symbols {
    pub fn new(display: Display) -> Self {
        let color = style::theme(display.mode).palette().text;
        // In the order of `Symbol`.
        let names = [
            c"captions.bubble",
            c"gauge.with.dots.needle.50percent",
            c"gearshape",
            c"arrow.up.left.and.arrow.down.right",
            c"doc.on.doc",
            c"checkmark",
            c"waveform",
        ];
        Self(names.map(|name| {
            let side = (SIZE * display.scale.max(1.0)).round() as usize;
            let pixels = tinted(&draw(name, side)?, color);
            Some(image::Handle::from_rgba(side as u32, side as u32, pixels))
        }))
    }

    /// `fallback` is shown if there is no such symbol.
    pub fn view<'a, Message: 'a>(
        &self,
        symbol: Symbol,
        size: f32,
        fallback: &'a str,
    ) -> Element<'a, Message> {
        match &self.0[symbol as usize] {
            Some(handle) => image(handle.clone()).width(size).height(size).into(),
            None => text(fallback).into(),
        }
    }
}

/// Keeps how opaque each pixel is and replaces its color.
fn tinted(pixels: &[u8], color: Color) -> Vec<u8> {
    let [r, g, b, _] = color.into_rgba8();
    let opacities = pixels.iter().skip(3).step_by(4);
    opacities.flat_map(|a| [r, g, b, *a]).collect()
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Extent {
    width: f64,
    height: f64,
}

// SAFETY: two `f64`, as in `CGSize`.
unsafe impl Encode for Extent {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Origin {
    x: f64,
    y: f64,
}

// SAFETY: two `f64`, as in `CGPoint`.
unsafe impl Encode for Origin {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Area {
    origin: Origin,
    size: Extent,
}

// SAFETY: a point and a size, as in `CGRect`.
unsafe impl Encode for Area {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[Origin::ENCODING, Extent::ENCODING]);
}

/// The RGBA pixels of a symbol in the middle of a square.
fn draw(name: &CStr, side: usize) -> Option<Vec<u8>> {
    // SAFETY: every object is used only inside the pool, and the bitmap is released once after
    // its pixels are copied. AppKit allocates the bitmap with the format asked for here, 4 bytes
    // for each pixel and no padding, so it holds `side * side * 4` bytes. Drawing goes to a
    // context of its own, which AppKit allows on any thread.
    autoreleasepool(|_| unsafe {
        let string = |text: &CStr| -> *mut AnyObject {
            let text: *const c_char = text.as_ptr();
            msg_send![class!(NSString), stringWithUTF8String: text]
        };
        let none: *mut AnyObject = std::ptr::null_mut();
        let symbol: *mut AnyObject = msg_send![
            class!(NSImage),
            imageWithSystemSymbolName: string(name),
            accessibilityDescription: none
        ];
        if symbol.is_null() {
            return None;
        }
        // Drawn from outlines at the size needed, so it is sharp.
        let points = side as f64 * 0.8;
        let regular = 0.0_f64;
        let shape: *mut AnyObject = msg_send![
            class!(NSImageSymbolConfiguration),
            configurationWithPointSize: points,
            weight: regular
        ];
        let symbol: *mut AnyObject = msg_send![symbol, imageWithSymbolConfiguration: shape];
        if symbol.is_null() {
            return None;
        }
        let size: Extent = msg_send![symbol, size];

        let bitmap: *mut AnyObject = msg_send![class!(NSBitmapImageRep), alloc];
        let planes: *mut *mut u8 = std::ptr::null_mut();
        let (width, bits, samples) = (side as isize, 8_isize, 4_isize);
        let bitmap: *mut AnyObject = msg_send![
            bitmap,
            initWithBitmapDataPlanes: planes,
            pixelsWide: width,
            pixelsHigh: width,
            bitsPerSample: bits,
            samplesPerPixel: samples,
            hasAlpha: Bool::YES,
            isPlanar: Bool::NO,
            colorSpaceName: string(c"NSDeviceRGBColorSpace"),
            bytesPerRow: width * 4,
            bitsPerPixel: 32_isize
        ];
        if bitmap.is_null() {
            return None;
        }
        let context: *mut AnyObject = msg_send![
            class!(NSGraphicsContext),
            graphicsContextWithBitmapImageRep: bitmap
        ];
        let data: *const u8 = msg_send![bitmap, bitmapData];
        let pixels = (!context.is_null() && !data.is_null()).then(|| {
            let () = msg_send![class!(NSGraphicsContext), saveGraphicsState];
            let () = msg_send![class!(NSGraphicsContext), setCurrentContext: context];
            let side = side as f64;
            let fit = (side / size.width.max(size.height)).min(1.0);
            let (width, height) = (size.width * fit, size.height * fit);
            let middle = Area {
                origin: Origin {
                    x: (side - width) / 2.0,
                    y: (side - height) / 2.0,
                },
                size: Extent { width, height },
            };
            let () = msg_send![symbol, drawInRect: middle];
            let () = msg_send![class!(NSGraphicsContext), restoreGraphicsState];
            std::slice::from_raw_parts(data, side as usize * side as usize * 4).to_vec()
        });
        let () = msg_send![bitmap, release];
        pixels
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_draws_every_symbol_and_an_unknown_one_is_left_out() {
        let display = Display {
            mode: iced::theme::Mode::Light,
            scale: 2.0,
        };
        assert!(Symbols::new(display).0.iter().all(Option::is_some));
        let pixels = draw(c"gearshape", 36).unwrap();
        let opaque = pixels.chunks(4).filter(|pixel| pixel[3] > 128).count();
        // An outline covers a part of the square, neither nothing nor all of it.
        assert!((50..900).contains(&opaque), "{opaque}");
        assert!(draw(c"no.such.symbol", 36).is_none());
    }

    #[test]
    fn a_tint_keeps_the_shape() {
        let pixels = [0, 0, 0, 255, 9, 9, 9, 0];
        let tinted = tinted(&pixels, Color::from_rgb8(1, 2, 3));
        assert_eq!(tinted, [1, 2, 3, 255, 1, 2, 3, 0]);
    }
}
