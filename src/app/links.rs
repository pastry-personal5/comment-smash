//! Opens things outside the app.

pub trait Links: Send + Sync {
    /// Shows the folder with the logs in Finder.
    fn show_logs(&self);
}
