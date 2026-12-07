//! The resources the features are carried out through. `app.data.contracts`
//! ([`contract`]) holds the library-connection port; `app.data.domain`
//! ([`domain`]) holds the gate, cover decoding, the library thread's
//! re-exports, and the OS adapters, which are Qt- or platform-bound and stay
//! here.

pub(crate) use crate::data_contracts as contract;
pub(crate) mod domain;
