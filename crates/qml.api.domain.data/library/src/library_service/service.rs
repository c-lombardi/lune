use std::sync::mpsc::Sender;

use super::job::Job;
use crate::writer::Writes;

pub struct LibraryService {
    pub(crate) jobs: Sender<Job>,
    pub(crate) writes: Writes,
}
