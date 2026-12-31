//! Finds where widgets are on screen, which Iced otherwise keeps to itself.

use iced::advanced::widget::operation::{Operation, Outcome, Scrollable};
use iced::advanced::widget::{Id, operate};
use iced::{Rectangle, Task, Vector};

/// The bounds of the container `id`, as they appear in its window.
pub fn bounds(id: Id) -> Task<Rectangle> {
    operate(Bounds {
        id,
        entering: Vector::ZERO,
        scrolled: Vector::ZERO,
        found: None,
    })
}

struct Bounds {
    id: Id,
    /// The offset of the scrollable whose content is traversed next.
    entering: Vector,
    scrolled: Vector,
    found: Option<Rectangle>,
}

impl Operation<Rectangle> for Bounds {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Rectangle>)) {
        let outside = self.scrolled;
        self.scrolled = outside + std::mem::replace(&mut self.entering, Vector::ZERO);
        operate(self);
        self.scrolled = outside;
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&self.id) {
            self.found = Some(bounds - self.scrolled);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entering = translation;
    }

    fn finish(&self) -> Outcome<Rectangle> {
        self.found.map_or(Outcome::None, Outcome::Some)
    }
}

/// The offset that centers the container `item` in the scrollable `list`, and the largest offset.
pub fn centering_offset(list: Id, item: Id) -> Task<(f32, f32)> {
    place(list, item).map(|(view, content, item)| center(view.height, content, item))
}

/// How far the container `item` is below the start of the content of the scrollable `list`.
pub fn top(list: Id, item: Id) -> Task<f32> {
    place(list, item).map(|(_, content, item)| item.y - content.y)
}

/// The bounds of the scrollable `list`, of its content, and of the container `item` in it.
fn place(list: Id, item: Id) -> Task<Place> {
    operate(Placing {
        list,
        item,
        view: None,
        found: None,
    })
}

type Place = (Rectangle, Rectangle, Rectangle);

struct Placing {
    list: Id,
    item: Id,
    view: Option<(Rectangle, Rectangle)>,
    found: Option<Rectangle>,
}

impl Operation<Place> for Placing {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Place>)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&self.item) {
            self.found = Some(bounds);
        }
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        if id == Some(&self.list) {
            self.view = Some((bounds, content));
        }
    }

    fn finish(&self) -> Outcome<Place> {
        match (self.view, self.found) {
            (Some((view, content)), Some(item)) => Outcome::Some((view, content, item)),
            _ => Outcome::None,
        }
    }
}

fn center(view_height: f32, content: Rectangle, item: Rectangle) -> (f32, f32) {
    let largest = (content.height - view_height).max(0.0);
    let offset = item.center_y() - content.y - view_height / 2.0;
    (offset.clamp(0.0, largest), largest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::{Point, Size};

    #[test]
    fn centers_an_item_within_the_scroll_range() {
        let content = Rectangle::new(Point::new(0.0, 40.0), Size::new(100.0, 1000.0));
        let item = |y| Rectangle::new(Point::new(0.0, y), Size::new(100.0, 20.0));
        assert_eq!(center(200.0, content, item(530.0)), (400.0, 800.0));
        assert_eq!(center(200.0, content, item(40.0)), (0.0, 800.0));
        assert_eq!(center(200.0, content, item(1020.0)), (800.0, 800.0));
    }
}
