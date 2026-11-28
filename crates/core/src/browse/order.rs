//! The orders groupings list tracks in, and which way their albums go.

use std::cmp::Ordering;

use crate::query::ListTrack;

#[derive(Clone, Copy)]
pub(super) enum Order {
    Catalog,
    Year,
    Added,
    Played,
}

impl Order {
    /// In declaration order, so [`Catalog`](super::Catalog) can index its
    /// orders by discriminant.
    pub(super) const ALL: [Self; 4] = [Self::Catalog, Self::Year, Self::Added, Self::Played];

    pub(super) fn def(self) -> OrderDef {
        match self {
            Self::Catalog => OrderDef {
                tracks: TrackOrder::Catalog,
                direction: Direction::UserPicks {
                    within: |t| &t.album_artist_key,
                },
                depends_on_played: false,
            },
            Self::Year => OrderDef {
                tracks: TrackOrder::StableBy(|a, b| {
                    let year = |t: &ListTrack| (t.album_year.is_none(), t.album_year);
                    year(a).cmp(&year(b))
                }),
                direction: Direction::UserPicks { within: |_| "" },
                depends_on_played: false,
            },
            Self::Added => OrderDef {
                tracks: TrackOrder::AlbumRecency(Date::Added),
                direction: Direction::AlwaysNewestFirst,
                depends_on_played: false,
            },
            Self::Played => OrderDef {
                tracks: TrackOrder::AlbumRecency(Date::Played),
                direction: Direction::AlwaysNewestFirst,
                depends_on_played: true,
            },
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct OrderDef {
    pub(super) tracks: TrackOrder,
    pub(super) direction: Direction,
    /// Whether [`Catalog::record_play`](super::Catalog::record_play) makes it
    /// out of date.
    pub(super) depends_on_played: bool,
}

#[derive(Clone, Copy)]
pub(super) enum TrackOrder {
    Catalog,
    /// Catalog order, stably sorted by this.
    StableBy(fn(&ListTrack, &ListTrack) -> Ordering),
    /// Only albums with this date, by their newest, newest first.
    AlbumRecency(Date),
}

/// A date a track has, or doesn't.
#[derive(Clone, Copy)]
pub(super) enum Date {
    Added,
    /// The latest play, counting the ones recorded since the catalog was built.
    Played,
}

#[derive(Clone, Copy)]
pub(super) enum Direction {
    /// [`Catalog::newest_first`](super::Catalog::newest_first) lists years
    /// descending among the albums that share this key, keeping the order of
    /// the keys.
    UserPicks {
        within: fn(&ListTrack) -> &str,
    },
    AlwaysNewestFirst,
}

#[cfg(test)]
#[path = "../tests/browse/order_test.rs"]
mod tests;
