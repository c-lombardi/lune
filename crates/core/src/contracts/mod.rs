//! The ports this crate's logic requires, kept apart from the types that
//! satisfy them: each implementation is its own file beside this directory.

mod gain_source;

pub use gain_source::GainSource;
