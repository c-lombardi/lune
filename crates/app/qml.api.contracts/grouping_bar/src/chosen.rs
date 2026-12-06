use domain_grouping_bar_contracts::Selection;

use crate::GroupingBarView;

/// What a choice resolved to, and the bar as it is after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    pub selection: Selection,
    pub view: GroupingBarView,
}
