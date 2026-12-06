//! The GroupingBar's composition root, and the adapter between its grouping
//! model and `lune-core`'s.
//!
//! This is the only place that knows which implementation of each port the
//! app uses: it builds the API from the domain, session, and data crates,
//! and it translates between the slice's `Grouping` and the engine's, which
//! is where the two models meet. The `core_grouping` and `domain_grouping`
//! matches are exhaustive over both enums, so adding a variant to either one
//! stops compiling until the other is mapped; the tests below also check
//! that every variant has the same saved name on both sides.

use std::path::Path;
use std::sync::OnceLock;

use api_grouping_bar::GroupingBar;
use api_grouping_bar_contracts::{ApiError, Chosen, GroupingBarApi, GroupingBarView};
use domain_data_grouping_bar::FileGroupingStore;
use domain_grouping_bar::StandardGroupingDomain;
use domain_grouping_bar_contracts::{
    Grouping as DomainGrouping, GroupingListener, Selection, TabKind,
};
use domain_session_grouping_bar::SharedGroupingSession;
use lune_core::{Grouping, Source};

/// The file the chosen source is kept in, beside the saved window state.
pub const FILE_NAME: &str = "grouping_bar";

static BAR: OnceLock<Option<GroupingBar>> = OnceLock::new();

/// Builds the bar beside `state_path` and restores the source it saved.
///
/// A store that cannot be read is logged and started from scratch, so a
/// damaged config file never keeps the UI from running.
pub fn init(state_path: &Path) {
    let path = state_path.with_file_name(FILE_NAME);
    let bar = match GroupingBar::new(
        Box::new(StandardGroupingDomain),
        Box::new(SharedGroupingSession::default()),
        Box::new(FileGroupingStore::new(path.clone())),
    ) {
        Ok(bar) => bar,
        Err(err) => {
            tracing::warn!(%err, "the grouping bar's saved source could not be read; starting fresh");
            GroupingBar::unrestored(
                Box::new(StandardGroupingDomain),
                Box::new(SharedGroupingSession::default()),
                Box::new(FileGroupingStore::new(path)),
            )
        }
    };
    let _ = BAR.set(Some(bar));
}

fn bar() -> Option<&'static GroupingBar> {
    BAR.get().and_then(Option::as_ref)
}

/// The bar's tabs, with its own idea of the current one.
pub fn view() -> GroupingBarView {
    bar().map_or_else(GroupingBarView::default, |bar| bar.view())
}

/// Chooses tab `id` through the API: the domain resolves it, the session
/// remembers and announces it, and the data layer saves it.
pub fn choose(id: &str) -> Result<Chosen, ApiError> {
    let Some(bar) = bar() else {
        return Err(ApiError::UnknownTab);
    };
    bar.choose(id)
}

/// Told each time the chosen source changes, and once with the current one
/// when subscribing.
pub fn subscribe(listener: GroupingListener) {
    if let Some(bar) = bar() {
        bar.subscribe(listener);
    }
}

/// The grouping `lune-core` browses `grouping` by.
pub(crate) fn core_grouping(grouping: DomainGrouping) -> Grouping {
    match grouping {
        DomainGrouping::AlbumArtist => Grouping::AlbumArtist,
        DomainGrouping::Artist => Grouping::Artist,
        DomainGrouping::Album => Grouping::Album,
        DomainGrouping::Year => Grouping::Year,
        DomainGrouping::Genre => Grouping::Genre,
        DomainGrouping::FileType => Grouping::FileType,
        DomainGrouping::RecentlyAdded => Grouping::RecentlyAdded,
        DomainGrouping::RecentlyPlayed => Grouping::RecentlyPlayed,
    }
}

/// The GroupingBar's grouping for `grouping`.
pub(crate) fn domain_grouping(grouping: Grouping) -> DomainGrouping {
    match grouping {
        Grouping::AlbumArtist => DomainGrouping::AlbumArtist,
        Grouping::Artist => DomainGrouping::Artist,
        Grouping::Album => DomainGrouping::Album,
        Grouping::Year => DomainGrouping::Year,
        Grouping::Genre => DomainGrouping::Genre,
        Grouping::FileType => DomainGrouping::FileType,
        Grouping::RecentlyAdded => DomainGrouping::RecentlyAdded,
        Grouping::RecentlyPlayed => DomainGrouping::RecentlyPlayed,
    }
}

/// The source `selection` shows.
pub(crate) fn core_source(selection: Selection) -> Option<Source> {
    if selection.kind == TabKind::Playlists {
        return Some(Source::Playlist { id: None });
    }
    selection
        .grouping
        .map(|grouping| Source::Library(core_grouping(grouping)))
}

/// What QML calls `kind`: the tab kind of `source`.
pub fn kind(source: Source) -> &'static str {
    match source {
        Source::Library(_) => TabKind::Grouping.name(),
        Source::Playlist { .. } => TabKind::Playlists.name(),
    }
}

/// The id the bar uses for `source`.
pub fn id_of(source: Source) -> &'static str {
    match source {
        Source::Library(grouping) => domain_grouping(grouping).name(),
        Source::Playlist { .. } => TabKind::Playlists.name(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_grouping_models_name_every_variant_the_same() {
        for grouping in DomainGrouping::ALL {
            assert_eq!(
                core_grouping(grouping).name(),
                grouping.name(),
                "{grouping:?}"
            );
        }
        for grouping in Grouping::ALL {
            assert_eq!(
                domain_grouping(grouping).name(),
                grouping.name(),
                "{grouping:?}"
            );
        }
    }

    #[test]
    fn the_bar_ids_are_the_engine_grouping_names() {
        for grouping in Grouping::ALL {
            let id = id_of(Source::Library(grouping));
            assert_eq!(
                DomainGrouping::from_name(id),
                Some(domain_grouping(grouping)),
                "{grouping:?}"
            );
        }
    }

    #[test]
    fn a_selection_maps_to_the_source_it_shows() {
        for grouping in Grouping::ALL {
            let selection = Selection {
                kind: TabKind::Grouping,
                grouping: Some(domain_grouping(grouping)),
            };
            assert_eq!(core_source(selection), Some(Source::Library(grouping)));
        }
        assert_eq!(
            core_source(Selection {
                kind: TabKind::Playlists,
                grouping: None,
            }),
            Some(Source::Playlist { id: None })
        );
    }
}
