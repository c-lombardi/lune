use super::*;

#[test]
fn only_groupings_ordered_by_date_have_no_album_direction() {
    for grouping in Grouping::ALL {
        let by_date = matches!(grouping, Grouping::RecentlyAdded | Grouping::RecentlyPlayed);
        assert_eq!(grouping.has_album_direction(), !by_date, "{grouping:?}");
    }
}

/// No wildcard arm, so a new grouping doesn't compile until it's counted here.
fn grouping_count() -> usize {
    match Grouping::AlbumArtist {
        Grouping::AlbumArtist
        | Grouping::Artist
        | Grouping::Album
        | Grouping::Year
        | Grouping::Genre
        | Grouping::FileType
        | Grouping::RecentlyAdded
        | Grouping::RecentlyPlayed => 8,
    }
}

#[test]
fn all_has_every_grouping_once_in_declaration_order() {
    assert_eq!(Grouping::ALL.len(), grouping_count());
    for (i, grouping) in Grouping::ALL.into_iter().enumerate() {
        assert_eq!(grouping as usize, i, "{grouping:?}");
    }
}

#[test]
fn a_groupings_name_is_the_one_it_is_saved_under() {
    for grouping in Grouping::ALL {
        assert_eq!(
            toml::Value::try_from(grouping).unwrap().as_str(),
            Some(grouping.name())
        );
        assert_eq!(Grouping::from_name(grouping.name()), Some(grouping));
    }
}

#[test]
fn an_unknown_grouping_name_is_no_grouping() {
    assert_eq!(Grouping::from_name(""), None);
    assert_eq!(Grouping::from_name("AlbumArtist"), None);
    assert_eq!(Grouping::from_name("album"), Some(Grouping::Album));
    assert_eq!(Grouping::from_name("albums"), None);
}
