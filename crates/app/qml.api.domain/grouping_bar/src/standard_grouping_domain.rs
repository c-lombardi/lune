use domain_grouping_bar_contracts::{
    ChooseError, Grouping, GroupingDomain, Selection, Tab, TabKind,
};

/// The bar Lune ships with: one tab per grouping, then the playlists.
#[derive(Debug, Clone, Copy, Default)]
pub struct StandardGroupingDomain;

impl GroupingDomain for StandardGroupingDomain {
    fn tabs(&self) -> Vec<Tab> {
        let groupings = Grouping::ALL.into_iter().map(|grouping| Tab {
            kind: TabKind::Grouping,
            grouping: Some(grouping),
            title: grouping.title(),
        });
        let playlists = std::iter::once(Tab {
            kind: TabKind::Playlists,
            grouping: None,
            title: "Playlists",
        });
        groupings.chain(playlists).collect()
    }

    fn resolve(&self, id: &str) -> Result<Selection, ChooseError> {
        if id == TabKind::Playlists.name() {
            return Ok(Selection {
                kind: TabKind::Playlists,
                grouping: None,
            });
        }
        Grouping::from_name(id)
            .map(|grouping| Selection {
                kind: TabKind::Grouping,
                grouping: Some(grouping),
            })
            .ok_or(ChooseError::UnknownTab)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_a_tab_for_every_grouping_and_the_playlists() {
        let tabs = StandardGroupingDomain.tabs();
        assert_eq!(tabs.len(), Grouping::ALL.len() + 1);
        assert_eq!(tabs.last().map(Tab::id), Some("playlists"));
    }

    #[test]
    fn every_tab_it_lists_can_be_chosen() {
        for tab in StandardGroupingDomain.tabs() {
            let selection = StandardGroupingDomain.resolve(tab.id()).unwrap();
            assert_eq!(selection.id(), tab.id());
            assert_eq!(selection.kind, tab.kind);
        }
    }

    #[test]
    fn rejects_an_unknown_tab() {
        assert_eq!(
            StandardGroupingDomain.resolve("nope"),
            Err(ChooseError::UnknownTab)
        );
    }
}
