//! The library writer: the one thread, and the one connection, that writes
//! the library, so writes never wait on SQLite's lock for one another. Saves
//! and removing unavailable tracks go ahead of scan writes, so they wait for
//! one scan batch at most. A scan writes one batch at a time and waits for
//! it, which keeps its writes from piling up.

use std::collections::HashSet;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, PoisonError};

use lune_core::{CoreError, Library};

use session_state_contracts::{Save, SaveSink};

use crate::contracts::SessionSaves;
use crate::library_service::Job;

mod close_on_exit;
mod lanes;
mod queue_save_failures;
mod saver;
mod write;
mod writer_loop;
mod writes;

use close_on_exit::CloseOnExit;
use lanes::Lanes;
use saver::Saver;
pub use write::Write;
use writer_loop::Writer;
pub use writes::Writes;

impl Write {
    fn urgent(&self) -> bool {
        matches!(
            self,
            Self::Abandon(_) | Self::ForgetMissing(_) | Self::Save(_) | Self::Flush(_)
        )
    }
}

impl Writes {
    /// Dropped if the writes are closed.
    pub fn send(&self, write: Write) {
        let (lanes, ready) = &*self.0;
        let mut lanes = lanes.lock().unwrap_or_else(PoisonError::into_inner);
        if lanes.closed {
            return;
        }
        if write.urgent() {
            lanes.urgent.push_back(write);
        } else {
            lanes.bulk.push_back(write);
        }
        ready.notify_one();
    }

    /// Drops the writes waiting and any sent later, and ends the writer.
    pub fn close(&self) {
        let (lanes, ready) = &*self.0;
        let mut lanes = lanes.lock().unwrap_or_else(PoisonError::into_inner);
        lanes.closed = true;
        lanes.urgent.clear();
        lanes.bulk.clear();
        ready.notify_all();
    }

    pub fn is_closed(&self) -> bool {
        let (lanes, _) = &*self.0;
        lanes.lock().unwrap_or_else(PoisonError::into_inner).closed
    }

    /// Waits until the urgent writes sent before it are done (see
    /// [`Write::Flush`]), or the writes are closed.
    pub fn flush(&self) {
        let (done, finished) = mpsc::channel();
        self.send(Write::Flush(done));
        let _ = finished.recv();
    }

    /// The next write, urgent ones first; `None` once closed.
    fn next(&self) -> Option<Write> {
        let (lanes, ready) = &*self.0;
        let mut lanes = lanes.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if lanes.closed {
                return None;
            }
            if let Some(write) = lanes.urgent.pop_front().or_else(|| lanes.bulk.pop_front()) {
                return Some(write);
            }
            lanes = ready.wait(lanes).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// The saves waiting at the front of the urgent lane, so a burst is
    /// written as one.
    fn saves(&self) -> Vec<Save> {
        let (lanes, _) = &*self.0;
        let mut lanes = lanes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut saves = Vec::new();
        while let Some(Write::Save(_)) = lanes.urgent.front() {
            if let Some(Write::Save(save)) = lanes.urgent.pop_front() {
                saves.push(save);
            }
        }
        saves
    }
}

impl SaveSink for Writes {
    fn save(&self, save: Save) {
        self.send(Write::Save(save));
    }

    fn flush(&self) {
        Writes::flush(self);
    }
}

pub fn spawn(library: Library, writes: Writes, jobs: Sender<Job>, session: Arc<dyn SessionSaves>) {
    let closed = CloseOnExit {
        writes: writes.clone(),
        jobs: jobs.clone(),
    };
    let spawned = std::thread::Builder::new()
        .name("lune-writer".into())
        .spawn(move || {
            let writes = closed.writes.clone();
            let _closed = closed;
            let mut writer = Writer {
                saver: Saver::new(&library, session),
                library,
                folders: Vec::new(),
                roots: Vec::new(),
                abandoned: HashSet::new(),
                jobs,
            };
            while let Some(write) = writes.next() {
                writer.write(write, &writes);
            }
        });
    // A thread that can't start drops its closure, and `closed` with it.
    if let Err(err) = spawned {
        tracing::error!(%err, "could not start the library writer");
    }
}

impl Drop for CloseOnExit {
    fn drop(&mut self) {
        self.writes.close();
        let _ = self.jobs.send(Job::WriterClosed);
    }
}

impl Writer {
    fn write(&mut self, write: Write, writes: &Writes) {
        match write {
            Write::Scan {
                scan,
                mut write,
                reply,
            } => {
                let applied = if self.abandoned.contains(&scan) {
                    Err(CoreError::Closed)
                } else {
                    write.retain_within(&self.roots);
                    self.library.apply_scan_write(write)
                };
                let _ = reply.send(applied);
            }
            Write::Abandon(scan) => {
                self.abandoned.insert(scan);
                let _ = self.jobs.send(Job::Abandoned);
            }
            Write::Folders { folders, roots } => {
                self.folders = folders;
                self.roots = roots;
            }
            Write::Prune(roots) => {
                let pruned = self.library.prune(&self.folders, roots.as_deref());
                let _ = self.jobs.send(Job::Pruned(pruned));
            }
            Write::RecordScan {
                folder,
                at,
                mode,
                took,
            } => {
                let recorded = if self.folders.contains(&folder) {
                    self.library.record_folder_scan(&folder, at, mode, took)
                } else {
                    Ok(())
                };
                let _ = self.jobs.send(Job::Recorded(recorded));
            }
            Write::ForgetMissing(ids) => {
                let forgot = match ids {
                    Some(ids) => self.library.forget_missing(&ids),
                    None => self.library.forget_all_missing(),
                };
                let _ = self.jobs.send(Job::Forgot(forgot));
            }
            Write::Save(save) => {
                let mut batch = vec![save];
                batch.extend(writes.saves());
                self.saver.write(&mut self.library, &batch);
            }
            Write::Flush(done) => {
                let _ = done.send(());
            }
        }
    }
}

#[cfg(test)]
#[path = "writer_test.rs"]
mod tests;
