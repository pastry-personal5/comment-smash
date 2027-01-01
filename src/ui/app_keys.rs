//! Keeps shortcuts of the app away from text fields, which would type the R of ⌘R.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay, renderer};
use iced::keyboard::{Event::KeyPressed, Key, key::Named};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

struct AppKeys<'a, Message> {
    content: Element<'a, Message>,
    takes_escape: bool,
}

/// `takes_escape` closes a dialog at once, instead of only leaving the field first.
pub fn app_keys<'a, Message: 'a>(
    content: Element<'a, Message>,
    takes_escape: bool,
) -> Element<'a, Message> {
    Element::new(AppKeys {
        content,
        takes_escape,
    })
}

fn is_for_app(event: &Event, takes_escape: bool) -> bool {
    let Event::Keyboard(KeyPressed {
        key,
        physical_key,
        modifiers,
        ..
    }) = event
    else {
        return false;
    };
    if *key == Key::Named(Named::Escape) {
        return takes_escape;
    }
    // Fields copy, cut, paste and select all.
    let letter = key.to_latin(*physical_key);
    let is_text = matches!(key, Key::Character(_));
    is_text && modifiers.command() && !matches!(letter, Some('a' | 'c' | 'v' | 'x'))
}

impl<Message> Widget<Message, Theme, Renderer> for AppKeys<'_, Message> {
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if !is_for_app(event, self.takes_escape) {
            self.content.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    // The rest only passes on.

    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let content = self.content.as_widget();
        content.draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(tree, layout, renderer, operation);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'a>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        let content = self.content.as_widget_mut();
        content.overlay(tree, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::{Location, Modifiers, key};

    #[test]
    fn fields_get_text_and_editing_keys_only() {
        let is_for_app = |key: Key, code, modifiers, takes_escape| {
            let event = Event::Keyboard(KeyPressed {
                modified_key: key.clone(),
                key,
                physical_key: key::Physical::Code(code),
                location: Location::Standard,
                modifiers,
                text: None,
                repeat: false,
            });
            super::is_for_app(&event, takes_escape)
        };
        let letter = |letter: &str| Key::Character(letter.into());
        let (command, none) = (Modifiers::COMMAND, Modifiers::empty());
        for (key, code) in [
            ("r", key::Code::KeyR),
            ("ㄱ", key::Code::KeyR),
            ("1", key::Code::Digit1),
        ] {
            assert!(is_for_app(letter(key), code, command, false));
            assert!(!is_for_app(letter(key), code, none, false));
        }
        assert!(!is_for_app(letter("v"), key::Code::KeyV, command, false));
        assert!(!is_for_app(letter("ㅍ"), key::Code::KeyV, command, false));
        let backspace = Key::Named(Named::Backspace);
        assert!(!is_for_app(backspace, key::Code::Backspace, command, false));
        for takes_escape in [true, false] {
            let escape = Key::Named(Named::Escape);
            assert_eq!(
                is_for_app(escape, key::Code::Escape, none, takes_escape),
                takes_escape
            );
        }
    }
}
