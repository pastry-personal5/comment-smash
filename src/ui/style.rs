//! Colors, icons and small building blocks shared by every screen.

use iced::theme::{Mode, Palette};
use iced::widget::{button, column, container, image, row, text, text_input};
use iced::{Alignment, Border, Color, Element, Fill, Font, Theme, color, font};

use crate::domain::clubs::Club;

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

const VIVID_TINT: f32 = 0.1;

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

/// A fainter tint than [`highlighted`] with an outline, so that bright text stays readable.
pub fn vivid_highlighted(theme: &Theme) -> container::Style {
    let primary = theme.palette().primary;
    container::Style {
        border: Border::default().rounded(4).width(1.5).color(primary),
        ..container::background(primary.scale_alpha(VIVID_TINT))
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

/// `part` is how much of it is there, up to 1.
pub fn backdrop(part: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::background(Color::BLACK.scale_alpha(0.4 * part))
}

/// A dialog, rounder than the boxes in it.
pub fn dialog(theme: &Theme) -> container::Style {
    container::Style {
        border: boxed(theme).border.rounded(12),
        ..boxed(theme)
    }
}

/// The main sidebar. Its tint sets it apart from the plain sidebar of a page.
fn tinted_color(theme: &Theme) -> Color {
    let (surface, tint) = (surface_color(theme), theme.palette().primary);
    let mix = |a: f32, b: f32| a * 0.88 + b * 0.12;
    Color::from_rgb(
        mix(surface.r, tint.r),
        mix(surface.g, tint.g),
        mix(surface.b, tint.b),
    )
}

pub fn tinted(theme: &Theme) -> container::Style {
    container::background(tinted_color(theme))
}

/// Behind the selected item of a sidebar.
pub fn selection(theme: &Theme) -> container::Style {
    container::Style {
        border: Border::default().rounded(8),
        ..container::background(theme.palette().primary.scale_alpha(0.2))
    }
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

/// Looks like plain text, and shows what is selected.
pub fn read_only(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let style = text_input::default(theme, text_input::Status::Active);
    let border = match status {
        text_input::Status::Focused { .. } => line_color(theme),
        _ => Color::TRANSPARENT,
    };
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default().rounded(4).width(1).color(border),
        ..style
    }
}

/// The colors of Vivid captions. Light and dark use the same hues, and the colors of one theme
/// are equally bright. Each is readable on a plain and on a highlighted caption.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vivid {
    pub home: Color,
    pub away: Color,
    pub moment: Color,
    pub live: Color,
    /// For the times, one after the other.
    pub badges: [Color; 4],
}

/// `clubs` holds the home and the away club, if their own colors are wanted.
pub fn vivid(mode: Mode, clubs: [Option<&Club>; 2]) -> Vivid {
    let [pink, teal, orange, blue, green, purple] = match mode {
        Mode::Dark => [0xff7aa8, 0x04bba9, 0xff843f, 0x6ca7fe, 0x01bf35, 0xbb91ff],
        _ => [0xcf036e, 0x08786c, 0xb14c03, 0x0065da, 0x017c1f, 0x9521ff],
    }
    .map(rgb);
    let [home, away] = clubs.map(|club| club.and_then(|club| club_color(club, mode)));
    let home = home.unwrap_or(pink);
    let mut choices = [away.unwrap_or(teal), teal].into_iter();
    let away = choices.find(|color| !are_alike(home, *color));
    let away = away.unwrap_or(pink);
    let is_taken = are_alike(home, orange) || are_alike(away, orange);
    Vivid {
        home,
        away,
        moment: if is_taken { green } else { orange },
        // No club is purple.
        live: purple,
        badges: [pink, teal, orange, blue],
    }
}

fn rgb(hex: u32) -> Color {
    let [_, r, g, b] = hex.to_be_bytes();
    Color::from_rgb8(r, g, b)
}

/// Made darker or lighter than the real color where needed to stay readable. Clubs in black or
/// white get another color of theirs, because those look like ordinary text.
fn club_color(club: &Club, mode: Mode) -> Option<Color> {
    let (light, dark) = match club.id {
        "arsenal" | "bournemouth" | "brentford" | "fulham" | "liverpool" | "manchester-united"
        | "nottingham-forest" | "sunderland" => (0xd3132e, 0xff7d81),
        "aston-villa" => (0xa3104f, 0xfe7ba2),
        "brighton" | "chelsea" | "crystal-palace" | "everton" | "ipswich-town" => {
            (0x0065da, 0x6ca7fe)
        }
        "coventry-city" | "manchester-city" => (0x01729f, 0x0cb0f3),
        "hull-city" => (0x9e5a03, 0xf0930f),
        "leeds-united" => (0x7e6906, 0xc3a405),
        "newcastle-united" => (0x057583, 0x07b5cb),
        "tottenham-hotspur" => (0x3a55d9, 0x8fa4ff),
        _ => return None,
    };
    Some(rgb(if mode == Mode::Dark { dark } else { light }))
}

/// Whether two strong colors have nearly the same hue.
fn are_alike(a: Color, b: Color) -> bool {
    let apart = (hue(a) - hue(b)).abs();
    apart.min(360.0 - apart) < 30.0
}

/// In degrees.
fn hue(Color { r, g, b, .. }: Color) -> f32 {
    let most = r.max(g).max(b);
    let range = most - r.min(g).min(b);
    if range == 0.0 {
        return 0.0;
    }
    let sixth = if most == r {
        (g - b) / range
    } else if most == g {
        (b - r) / range + 2.0
    } else {
        (r - g) / range + 4.0
    };
    (sixth * 60.0).rem_euclid(360.0)
}

/// The time of a Vivid caption.
pub fn badge(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |theme| container::Style {
        text_color: Some(theme.palette().background),
        border: Border::default().rounded(4),
        ..container::background(color)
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
    fn vivid_colors_are_readable_and_never_look_alike() {
        use crate::domain::clubs::CLUBS;
        let clubs = || CLUBS.iter().map(Some).chain([None]);
        for mode in [Mode::Light, Mode::Dark] {
            let palette = theme(mode).palette();
            let (plain, tint) = (palette.background, palette.primary);
            let mix = |a: f32, b: f32| a * (1.0 - VIVID_TINT) + b * VIVID_TINT;
            let highlighted = Color::from_rgb(
                mix(plain.r, tint.r),
                mix(plain.g, tint.g),
                mix(plain.b, tint.b),
            );
            for (home, away) in clubs().flat_map(|home| clubs().map(move |away| (home, away))) {
                let colors = vivid(mode, [home, away]);
                let texts = [colors.home, colors.away, colors.moment, colors.live];
                for (index, color) in texts.iter().enumerate() {
                    let mut others = texts[..index].iter();
                    let is_alone = others.all(|other| !are_alike(*color, *other));
                    assert!(is_alone, "{mode:?} {home:?} {away:?} {index}");
                }
                for color in texts.into_iter().chain(colors.badges) {
                    for background in [plain, highlighted] {
                        let contrast = color.relative_contrast(background);
                        assert!(contrast >= 4.5, "{mode:?} {home:?} {away:?} {contrast}");
                    }
                }
            }
            assert!(CLUBS.iter().all(|club| club_color(club, mode).is_some()));
        }
    }

    #[test]
    fn text_has_enough_contrast_in_both_appearances() {
        for mode in [Mode::Light, Mode::Dark] {
            let theme = theme(mode);
            let palette = theme.palette();
            let backgrounds = [surface_color(&theme), tinted_color(&theme)];
            for background in [palette.background].into_iter().chain(backgrounds) {
                for foreground in [palette.text, muted_color(&theme), palette.danger] {
                    let contrast = foreground.relative_contrast(background);
                    assert!(contrast >= 4.5, "{mode:?} {foreground:?} {contrast}");
                }
            }
            assert!(palette.background.relative_contrast(palette.primary) >= 4.5);
        }
    }
}
