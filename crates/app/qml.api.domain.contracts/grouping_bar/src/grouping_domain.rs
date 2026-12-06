use crate::{ChooseError, Selection, Tab};

/// The business rules of the GroupingBar: which tabs it has, and what
/// choosing one of them means.
///
/// The API holds one of these; it never knows the implementation, and the
/// implementation never touches the session, the store, or QML.
pub trait GroupingDomain: Send + Sync {
    /// The bar's tabs, in the order it shows them.
    fn tabs(&self) -> Vec<Tab>;

    /// What choosing `id` selects, or [`ChooseError::UnknownTab`].
    fn resolve(&self, id: &str) -> Result<Selection, ChooseError>;
}
