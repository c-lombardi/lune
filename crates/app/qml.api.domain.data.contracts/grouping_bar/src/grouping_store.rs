use domain_grouping_bar_contracts::Selection;

use crate::StoreError;

/// Where the chosen source is kept between runs.
pub trait GroupingStore: Send + Sync {
    /// What was stored, or `None` when nothing has been.
    fn load(&self) -> Result<Option<Selection>, StoreError>;

    /// Stores `selection` as the source to restore next time.
    fn save(&self, selection: &Selection) -> Result<(), StoreError>;
}
