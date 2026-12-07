/// Where a drop would land, as the list draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropLine {
    None,
    /// On the row it would land before.
    Above,
    /// After the last row, where no row is there to show it above.
    Below,
}
