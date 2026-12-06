//! The data interactions behind the library API, with no Qt and no app
//! crate: [`library_service`] is the thread that keeps the DB in line with
//! the folders, and [`writer`] is the one connection that writes it.
//!
//! The UI only receives [`library_service::Update`]s; the writer takes
//! [`writer::Write`]s, and saves go through the session's
//! `domain-session-bench-library-player-preferences-queue-startup-window-layout-contracts::SaveSink`, which [`writer::Writes`]
//! implements.
//! The queue those saves carry is read through [`SessionSaves`], which the
//! app implements over the session.

pub mod library_service;
pub mod writer;

mod contracts;

pub use contracts::SessionSaves;

#[cfg(test)]
mod test_util;
