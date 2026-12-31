//! Colors, icons and small building blocks shared by every screen.

use iced::theme::{Mode, Palette};
use iced::widget::{button, column, container, image, row, text};
use iced::{Alignment, Border, Color, Element, Fill, Font, Theme, color, font};

const LIGHT: Palette = Palette {
    background: color!(0xffffff),
    text: color!(0x1c1c1e),
    primary: color!(0x0a5fd0),
    success: color!(0x1e7d32),
    warning: color!(0x9a5b00),
    danger: color!(0xb3261e),
};
const DARK: Palette = Palette {
    background: color!(0x1e1e20),
    text: color!(0xececee),
    primary: color!(0x6ba4ff),
    success: color!(0x6fcf7c),
    warning: color!(0xf0b429),
    danger: color!(0xff8a80),
};

/// Named because Iced's generic sans-serif has no bold match on macOS.
pub const REGULAR: Font = Font::with_name("Helvetica Neue");
pub const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..REGULAR
};

pub fn theme(mode: Mode) -> Theme {
    match mode {
        Mode::Dark => Theme::custom("Comment Smash Dark", DARK),
        _ => Theme::custom("Comment Smash Light", LIGHT),
    }
}

fn is_dark(theme: &Theme) -> bool {
    theme.palette().background == DARK.background
}

fn muted_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        color!(0xa9a9ae)
    } else {
        color!(0x5f5f64)
    }
}

fn surface_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        color!(0x29292c)
    } else {
        color!(0xf3f3f5)
    }
}

fn line_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        color!(0x48484c)
    } else {
        color!(0xcfcfd4)
    }
}

pub fn muted(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(muted_color(theme)),
    }
}

/// A bordered box, used for panels, cards and empty cells.
pub fn boxed(theme: &Theme) -> container::Style {
    container::Style {
        border: Border::default()
            .rounded(6)
            .width(1)
            .color(line_color(theme)),
        ..container::background(theme.palette().background)
    }
}

pub fn surface(theme: &Theme) -> container::Style {
    container::background(surface_color(theme))
}

pub fn highlighted(theme: &Theme) -> container::Style {
    container::Style {
        border: Border::default().rounded(4),
        ..container::background(theme.palette().primary.scale_alpha(0.22))
    }
}

/// The outline of the cell a dragged panel would land in.
pub fn drop_target(theme: &Theme) -> container::Style {
    let primary = theme.palette().primary;
    container::Style {
        border: Border::default().rounded(6).width(3).color(primary),
        ..container::background(primary.scale_alpha(0.15))
    }
}

pub fn drop_label(theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(theme.palette().background),
        border: Border::default().rounded(6),
        ..container::background(theme.palette().primary)
    }
}

pub fn line(theme: &Theme) -> container::Style {
    container::background(line_color(theme))
}

pub fn backdrop(_theme: &Theme) -> container::Style {
    container::background(Color::BLACK.scale_alpha(0.4))
}

/// A sidebar item or tab: plain text until it is selected or hovered.
pub fn choice(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = theme.palette();
        let background = match (selected, status) {
            (true, _) => Some(palette.primary.scale_alpha(0.2).into()),
            (false, button::Status::Hovered | button::Status::Pressed) => {
                Some(line_color(theme).scale_alpha(0.5).into())
            }
            _ => None,
        };
        button::Style {
            background,
            text_color: if status == button::Status::Disabled {
                palette.text.scale_alpha(0.45)
            } else {
                palette.text
            },
            border: Border::default().rounded(5),
            ..button::Style::default()
        }
    }
}

/// An ordinary button with a border, filled while `on`.
pub fn outlined(on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| button::Style {
        border: Border::default()
            .rounded(5)
            .width(1)
            .color(line_color(theme)),
        ..choice(on)(theme, status)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Icon {
    Help,
    Overall,
    Problems,
}

/// How bitmaps are chosen: Iced neither recolors them nor picks a resolution.
#[derive(Debug, Clone, Copy)]
pub struct Display {
    pub mode: Mode,
    pub scale: f32,
}

pub fn icon<'a, Message: 'a>(icon: Icon, display: Display) -> Element<'a, Message> {
    macro_rules! files {
        ($name:literal) => {
            [
                include_bytes!(concat!("../../assets/icons/", $name, "-light-16.png")).as_slice(),
                include_bytes!(concat!("../../assets/icons/", $name, "-light-32.png")),
                include_bytes!(concat!("../../assets/icons/", $name, "-dark-16.png")),
                include_bytes!(concat!("../../assets/icons/", $name, "-dark-32.png")),
            ]
        };
    }
    let files = match icon {
        Icon::Help => files!("help"),
        Icon::Overall => files!("overall"),
        Icon::Problems => files!("problems"),
    };
    let index = usize::from(display.mode == Mode::Dark) * 2 + usize::from(display.scale > 1.0);
    image(image::Handle::from_bytes(files[index]))
        .width(16)
        .height(16)
        .into()
}

/// The Guardian's own “Powered by” files, which its terms require beside its posts. Do not edit them.
pub fn guardian_logo<'a, Message: 'a>(mode: Mode) -> Element<'a, Message> {
    let file = match mode {
        Mode::Dark => include_bytes!("../../assets/guardian/powered-by-white.png").as_slice(),
        _ => include_bytes!("../../assets/guardian/powered-by-black.png"),
    };
    image(image::Handle::from_bytes(file))
        .width(140)
        .height(45)
        .into()
}

/// A titled group of values.
pub fn card<'a, Message: 'a>(
    title: Element<'a, Message>,
    body: impl Into<Element<'a, Message>>,
) -> container::Container<'a, Message> {
    container(column![title, body.into()].spacing(10))
        .padding(14)
        .width(Fill)
        .style(boxed)
}

/// A label at the left and a value or control at the right.
pub fn pair<'a, Message: 'a>(
    label: impl Into<Element<'a, Message>>,
    value: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![container(label).width(Fill), value.into()]
        .spacing(12)
        .align_y(Alignment::Center)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_has_enough_contrast_in_both_appearances() {
        for mode in [Mode::Light, Mode::Dark] {
            let theme = theme(mode);
            let palette = theme.palette();
            for background in [palette.background, surface_color(&theme)] {
                for foreground in [palette.text, muted_color(&theme), palette.danger] {
                    let contrast = foreground.relative_contrast(background);
                    assert!(contrast >= 4.5, "{mode:?} {foreground:?} {contrast}");
                }
            }
            assert!(palette.background.relative_contrast(palette.primary) >= 4.5);
        }
    }
}
