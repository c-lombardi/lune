use super::*;

fn row(art_id: Option<i64>) -> QueueRow {
    QueueRow {
        title: String::new(),
        artist: None,
        duration_ms: None,
        art_id,
        missing: false,
    }
}

#[test]
fn cover_rows_lists_every_queue_row_showing_each_cover() {
    // A track queued twice, and an album's tracks need not be adjacent.
    let rows = [
        row(Some(7)),
        row(None),
        row(Some(8)),
        row(Some(7)),
        row(Some(7)),
    ];
    let covers = cover_rows(&rows);
    assert_eq!(covers.len(), 2);
    assert_eq!(covers[&7], [0, 3, 4]);
    assert_eq!(covers[&8], [2]);
}

#[test]
fn cover_rows_skips_rows_without_a_cover_but_keeps_row_numbers() {
    let rows = [row(None), row(Some(7))];
    let covers = cover_rows(&rows);
    assert_eq!(covers.len(), 1);
    assert_eq!(covers[&7], [1]);
}

#[test]
fn cover_rows_of_an_empty_queue_is_empty() {
    assert!(cover_rows(&[]).is_empty());
}
