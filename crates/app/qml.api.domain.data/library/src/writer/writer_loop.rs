use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

use lune_core::Library;

use super::saver::Saver;
use crate::library_service::Job;

pub(crate) struct Writer {
    pub(crate) library: Library,
    pub(crate) saver: Saver,
    pub(crate) folders: Vec<PathBuf>,
    pub(crate) roots: Vec<PathBuf>,
    pub(crate) abandoned: HashSet<u64>,
    pub(crate) jobs: Sender<Job>,
}
