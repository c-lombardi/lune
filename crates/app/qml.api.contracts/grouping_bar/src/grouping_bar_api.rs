use domain_grouping_bar_contracts::GroupingListener;

use crate::{ApiError, Chosen, GroupingBarView};

/// What the QML bridge may ask the GroupingBar API.
pub trait GroupingBarApi: Send + Sync {
    /// The bar's tabs, with the current one marked.
    fn view(&self) -> GroupingBarView;

    /// Chooses the tab `id` and returns the selection it resolved to with
    /// the bar as it is after the choice.
    fn choose(&self, id: &str) -> Result<Chosen, ApiError>;

    /// Told each time the chosen source changes, and once with the current
    /// one when it subscribes.
    fn subscribe(&self, listener: GroupingListener);
}
