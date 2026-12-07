use std::io;
use std::path::Path;

pub trait FileManager {
    /// Shows `path` in its folder, selected where the file manager can
    /// select it. Blocks until the file manager has been asked, so call it
    /// off the UI thread.
    fn reveal(&self, path: &Path) -> io::Result<()>;
}
