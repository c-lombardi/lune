use std::sync::mpsc;

use super::*;
use crate::test_util::TempDir;

fn name(write: &Write) -> &'static str {
    match write {
        Write::Scan { .. } => "scan",
        Write::Folders(_) => "folders",
        Write::Prune => "prune",
        Write::RecordScan { .. } => "record",
        Write::ForgetMissing(_) => "forget",
        Write::Save(_) => "save",
        Write::Flush(_) => "flush",
    }
}

#[test]
fn urgent_writes_go_ahead_of_bulk_ones_and_each_lane_keeps_its_order() {
    let writes = Writes::default();
    writes.send(Write::Folders(Vec::new()));
    writes.send(Write::Prune);
    writes.send(Write::ForgetMissing(None));
    writes.send(Write::Save(Save::Queue));
    let order: Vec<&str> = (0..4).map(|_| name(&writes.next().unwrap())).collect();
    assert_eq!(order, ["forget", "save", "folders", "prune"]);
}

#[test]
fn a_burst_of_saves_is_taken_together_up_to_another_urgent_write() {
    let writes = Writes::default();
    for write in [
        Write::Save(Save::Queue),
        Write::Save(Save::Cursor),
        Write::Prune,
        Write::Save(Save::TrackChanged),
        Write::ForgetMissing(None),
        Write::Save(Save::Queue),
    ] {
        writes.send(write);
    }
    assert!(matches!(writes.next(), Some(Write::Save(Save::Queue))));
    assert_eq!(writes.saves(), [Save::Cursor, Save::TrackChanged]);
    assert_eq!(name(&writes.next().unwrap()), "forget");
}

#[test]
fn closed_writes_drop_what_waits_and_what_comes_later() {
    let writes = Writes::default();
    writes.send(Write::Prune);
    writes.close();
    writes.send(Write::Save(Save::Queue));
    assert!(writes.next().is_none());
}

#[test]
fn a_scan_of_a_folder_no_longer_listed_saves_nothing() {
    let dir = TempDir::new();
    dir.wav("a/1.wav");
    let a = dir.path().join("a");
    let db = dir.path().join("library.sqlite3");
    let library = Library::open(&db).unwrap();
    let reader = Library::open_read_only(&db).unwrap();
    let writes = Writes::default();
    let (jobs, _) = mpsc::channel();
    spawn(library, writes.clone(), jobs);

    let scan = |folders: Vec<PathBuf>| {
        writes.send(Write::Folders(folders));
        reader
            .scan_to(
                &a,
                ScanMode::Thorough,
                |_| {},
                || false,
                |write| {
                    let (reply, replied) = mpsc::channel();
                    writes.send(Write::Scan {
                        folder: a.clone(),
                        write,
                        reply,
                    });
                    replied.recv().unwrap()
                },
            )
            .unwrap()
    };
    assert_eq!(scan(Vec::new()).added, 0);
    assert!(reader.track_list().unwrap().is_empty());
    assert_eq!(scan(vec![a.clone()]).added, 1);
    assert_eq!(reader.track_list().unwrap().len(), 1);
}
