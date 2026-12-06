/// A grouping the library can be browsed by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grouping {
    AlbumArtist,
    Artist,
    Album,
    Year,
    Genre,
    FileType,
    RecentlyAdded,
    RecentlyPlayed,
}

impl Grouping {
    /// In the order the bar shows them.
    pub const ALL: [Self; 8] = [
        Self::AlbumArtist,
        Self::Artist,
        Self::Album,
        Self::Year,
        Self::Genre,
        Self::FileType,
        Self::RecentlyAdded,
        Self::RecentlyPlayed,
    ];

    /// The name it is saved and chosen under; QML uses it as the source id.
    pub const fn name(self) -> &'static str {
        match self {
            Self::AlbumArtist => "album_artist",
            Self::Artist => "artist",
            Self::Album => "album",
            Self::Year => "year",
            Self::Genre => "genre",
            Self::FileType => "file_type",
            Self::RecentlyAdded => "recently_added",
            Self::RecentlyPlayed => "recently_played",
        }
    }

    /// What its tab shows.
    pub const fn title(self) -> &'static str {
        match self {
            Self::AlbumArtist => "Album Artists",
            Self::Artist => "Artists",
            Self::Album => "Albums",
            Self::Year => "Years",
            Self::Genre => "Genres",
            Self::FileType => "File Types",
            Self::RecentlyAdded => "Recently Added",
            Self::RecentlyPlayed => "Recently Played",
        }
    }

    /// The grouping saved under `name`, if any.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|grouping| grouping.name() == name)
    }
}
