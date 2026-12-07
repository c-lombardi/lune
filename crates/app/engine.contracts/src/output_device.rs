#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputDevice {
    /// Stable across runs, so it can be saved.
    pub id: String,
    pub name: String,
}
