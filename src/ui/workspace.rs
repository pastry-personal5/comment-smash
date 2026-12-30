//! Where each panel is: docked in a grid cell, floating or hidden.

use iced::{Point, Rectangle, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    English,
    Corrected,
    Korean,
    Info,
}

impl Panel {
    pub const ALL: [Self; 4] = [Self::English, Self::Corrected, Self::Korean, Self::Info];
    pub const CAPTIONS: [Self; 3] = [Self::English, Self::Corrected, Self::Korean];

    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Corrected => "Corrected English",
            Self::Korean => "Korean",
            Self::Info => "Info",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Single,
    Columns2,
    Columns3,
    Rows2,
    Rows3,
    TwoByTwo,
}

impl Layout {
    pub const ALL: [Self; 6] = [
        Self::Single,
        Self::Columns2,
        Self::Columns3,
        Self::Rows2,
        Self::Rows3,
        Self::TwoByTwo,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Single => "Single",
            Self::Columns2 => "2 columns",
            Self::Columns3 => "3 columns",
            Self::Rows2 => "2 rows",
            Self::Rows3 => "3 rows",
            Self::TwoByTwo => "2 by 2",
        }
    }

    pub fn columns(self) -> usize {
        match self {
            Self::Single | Self::Rows2 | Self::Rows3 => 1,
            Self::Columns2 | Self::TwoByTwo => 2,
            Self::Columns3 => 3,
        }
    }

    pub fn rows(self) -> usize {
        match self {
            Self::Single | Self::Columns2 | Self::Columns3 => 1,
            Self::Rows2 | Self::TwoByTwo => 2,
            Self::Rows3 => 3,
        }
    }

    pub fn cells(self) -> usize {
        self.columns() * self.rows()
    }

    /// The next layout to use when this one is full.
    fn grown(self) -> Self {
        match self {
            Self::Single => Self::Columns2,
            Self::Columns2 => Self::Columns3,
            Self::Rows2 => Self::Rows3,
            Self::Columns3 | Self::Rows3 | Self::TwoByTwo => Self::TwoByTwo,
        }
    }

    /// The cell under `point`, or `None` outside the grid.
    pub fn cell_at(self, grid: Rectangle, point: Point) -> Option<usize> {
        if !grid.contains(point) {
            return None;
        }
        let size = self.cell_size(grid.size());
        let column = ((point.x - grid.x) / size.width) as usize;
        let row = ((point.y - grid.y) / size.height) as usize;
        Some(row.min(self.rows() - 1) * self.columns() + column.min(self.columns() - 1))
    }

    pub fn cell_size(self, grid: Size) -> Size {
        Size::new(
            grid.width / self.columns() as f32,
            grid.height / self.rows() as f32,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Docked(usize),
    Floating,
    Hidden { was_floating: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    layout: Layout,
    places: [Place; 4],
    last_cells: [Option<usize>; 4],
}

impl Default for Workspace {
    fn default() -> Self {
        let hidden = Place::Hidden {
            was_floating: false,
        };
        Self {
            layout: Layout::Single,
            places: [Place::Docked(0), hidden, hidden, hidden],
            last_cells: [Some(0), None, None, None],
        }
    }
}

impl Workspace {
    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub fn panel_in(&self, cell: usize) -> Option<Panel> {
        Panel::ALL
            .into_iter()
            .find(|panel| self.cell_of(*panel) == Some(cell))
    }

    pub fn cell_of(&self, panel: Panel) -> Option<usize> {
        match self.places[panel as usize] {
            Place::Docked(cell) => Some(cell),
            _ => None,
        }
    }

    pub fn is_floating(&self, panel: Panel) -> bool {
        self.places[panel as usize] == Place::Floating
    }

    pub fn is_visible(&self, panel: Panel) -> bool {
        !matches!(self.places[panel as usize], Place::Hidden { .. })
    }

    /// Shows a hidden panel where it last was.
    pub fn show(&mut self, panel: Panel) {
        match self.places[panel as usize] {
            Place::Hidden { was_floating: true } => self.float(panel),
            Place::Hidden { .. } => self.dock(panel),
            _ => {}
        }
    }

    pub fn hide(&mut self, panel: Panel) {
        if self.is_visible(panel) {
            self.places[panel as usize] = Place::Hidden {
                was_floating: self.is_floating(panel),
            };
        }
    }

    pub fn float(&mut self, panel: Panel) {
        self.places[panel as usize] = Place::Floating;
    }

    /// Docks a panel in its last cell or the first empty one, growing the grid if needed.
    pub fn dock(&mut self, panel: Panel) {
        if self.cell_of(panel).is_some() {
            return;
        }
        let last = self.last_cells[panel as usize].filter(|cell| self.is_empty(*cell));
        let cell = last.or_else(|| self.first_empty()).unwrap_or_else(|| {
            self.layout = self.layout.grown();
            self.first_empty().expect("a grown grid has an empty cell")
        });
        self.put(panel, cell);
    }

    /// Moves a docked panel to `cell`, swapping with any panel already there.
    pub fn move_to(&mut self, panel: Panel, cell: usize) {
        let Some(from) = self.cell_of(panel) else {
            return;
        };
        if cell >= self.layout.cells() {
            return;
        }
        let other = self.panel_in(cell);
        self.put(panel, cell);
        if let Some(other) = other.filter(|other| *other != panel) {
            self.put(other, from);
        }
    }

    pub fn move_to_next(&mut self, panel: Panel) {
        if let Some(cell) = self.cell_of(panel) {
            self.move_to(panel, (cell + 1) % self.layout.cells());
        }
    }

    /// Whether every docked panel fits in `layout`.
    pub fn allows(&self, layout: Layout) -> bool {
        let docked = Panel::ALL
            .into_iter()
            .filter(|panel| self.cell_of(*panel).is_some());
        docked.count() <= layout.cells()
    }

    pub fn set_layout(&mut self, layout: Layout) {
        if !self.allows(layout) {
            return;
        }
        self.layout = layout;
        for panel in Panel::ALL {
            if self
                .cell_of(panel)
                .is_some_and(|cell| cell >= layout.cells())
            {
                let cell = self.first_empty().expect("every docked panel fits");
                self.put(panel, cell);
            }
        }
    }

    fn put(&mut self, panel: Panel, cell: usize) {
        self.places[panel as usize] = Place::Docked(cell);
        self.last_cells[panel as usize] = Some(cell);
    }

    fn is_empty(&self, cell: usize) -> bool {
        cell < self.layout.cells() && self.panel_in(cell).is_none()
    }

    fn first_empty(&self) -> Option<usize> {
        (0..self.layout.cells()).find(|cell| self.is_empty(*cell))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Panel::*;

    fn cells(workspace: &Workspace) -> Vec<Option<Panel>> {
        (0..workspace.layout().cells())
            .map(|cell| workspace.panel_in(cell))
            .collect()
    }

    #[test]
    fn showing_panels_grows_columns_then_two_by_two() {
        let mut w = Workspace::default();
        assert_eq!(cells(&w), [Some(English)]);
        w.show(Corrected);
        assert_eq!(w.layout(), Layout::Columns2);
        w.show(Korean);
        assert_eq!(w.layout(), Layout::Columns3);
        w.show(Info);
        assert_eq!(w.layout(), Layout::TwoByTwo);
        assert_eq!(
            cells(&w),
            [Some(English), Some(Corrected), Some(Korean), Some(Info)]
        );
    }

    #[test]
    fn rows_grow_to_more_rows() {
        let mut w = Workspace::default();
        w.set_layout(Layout::Rows2);
        w.show(Korean);
        assert_eq!(w.layout(), Layout::Rows2);
        w.show(Info);
        assert_eq!(w.layout(), Layout::Rows3);
        w.show(Corrected);
        assert_eq!(w.layout(), Layout::TwoByTwo);
    }

    #[test]
    fn hiding_leaves_the_cell_empty_and_showing_returns_to_it() {
        let mut w = Workspace::default();
        w.show(Corrected);
        w.hide(English);
        assert_eq!(cells(&w), [None, Some(Corrected)]);
        w.show(English);
        assert_eq!(cells(&w), [Some(English), Some(Corrected)]);
    }

    #[test]
    fn a_taken_last_cell_uses_the_first_empty_one() {
        let mut w = Workspace::default();
        w.show(Korean);
        w.hide(Korean);
        w.move_to(English, 1);
        w.show(Korean);
        assert_eq!(cells(&w), [Some(Korean), Some(English)]);
    }

    #[test]
    fn a_closed_floating_panel_floats_again_and_docks_on_request() {
        let mut w = Workspace::default();
        w.show(Korean);
        w.float(Korean);
        assert_eq!(cells(&w), [Some(English), None]);
        w.hide(Korean);
        assert!(!w.is_visible(Korean));
        w.show(Korean);
        assert!(w.is_floating(Korean));
        w.dock(Korean);
        assert_eq!(cells(&w), [Some(English), Some(Korean)]);
    }

    #[test]
    fn moving_swaps_or_fills_and_next_wraps() {
        let mut w = Workspace::default();
        w.show(Corrected);
        w.move_to(English, 1);
        assert_eq!(cells(&w), [Some(Corrected), Some(English)]);
        w.move_to_next(English);
        assert_eq!(cells(&w), [Some(English), Some(Corrected)]);
        w.set_layout(Layout::Columns3);
        w.move_to(English, 2);
        assert_eq!(cells(&w), [None, Some(Corrected), Some(English)]);
        let before = w.clone();
        w.move_to(English, 3);
        w.move_to(English, 2);
        assert_eq!(w, before);
    }

    #[test]
    fn smaller_layouts_need_room_and_keep_every_panel() {
        let mut w = Workspace::default();
        w.show(Corrected);
        w.set_layout(Layout::TwoByTwo);
        w.move_to(Corrected, 3);
        assert!(!w.allows(Layout::Single));
        w.set_layout(Layout::Single);
        assert_eq!(w.layout(), Layout::TwoByTwo);
        w.set_layout(Layout::Rows2);
        assert_eq!(cells(&w), [Some(English), Some(Corrected)]);
    }

    #[test]
    fn finds_the_cell_under_a_point() {
        let grid = Rectangle::new(Point::new(100.0, 50.0), Size::new(400.0, 200.0));
        let at = |x, y| Layout::TwoByTwo.cell_at(grid, Point::new(x, y));
        assert_eq!(at(101.0, 51.0), Some(0));
        assert_eq!(at(499.0, 51.0), Some(1));
        assert_eq!(at(101.0, 249.0), Some(2));
        assert_eq!(at(499.0, 249.0), Some(3));
        assert_eq!(at(99.0, 51.0), None);
        assert_eq!(at(300.0, 251.0), None);
    }
}
