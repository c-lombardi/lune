use crate::ColumnView;

/// The columns' API: the table QML reads, and what hiding leaves showing.
pub trait ColumnsApi: Send + Sync {
    /// Every column, in display order.
    fn all(&self) -> Vec<ColumnView>;

    /// The columns the user may hide, in display order.
    fn hideable(&self) -> Vec<ColumnView>;

    /// The space between columns, in pixels.
    fn spacing(&self) -> f64;

    /// The columns left showing when QML's `hidden` names these.
    fn shown(&self, hidden: &[String]) -> Vec<ColumnView>;
}
