use super::*;

/// No wildcard arm, so a new field doesn't compile until it's counted here.
fn field_count() -> usize {
    match Field::AlbumArtist {
        Field::AlbumArtist
        | Field::Artist
        | Field::Album
        | Field::Year
        | Field::Genre
        | Field::FileType => 6,
    }
}

#[test]
fn all_has_every_field_once_in_declaration_order() {
    assert_eq!(Field::ALL.len(), field_count());
    for (i, field) in Field::ALL.into_iter().enumerate() {
        assert_eq!(field as usize, i, "{field:?}");
    }
}
