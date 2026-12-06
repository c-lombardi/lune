use crate::GroupingBarTab;

/// What the bar shows: its tabs, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupingBarView {
    pub tabs: Vec<GroupingBarTab>,
}
