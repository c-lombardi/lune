//! The window layout's rules: the state it restores, the layout QML reads,
//! and how the columns size.
//!
//! [`StandardWindowLayoutDomain`] is the only implementation; the API depends
//! on `domain-window-layout-contracts::WindowLayoutDomain`, so it can be
//! swapped or faked.
//!
//! The state the layout is saved *with* — the hidden columns, the browse
//! position, and the volume — belongs to the app's shared session, so it is a
//! port the API takes: `domain-session-window-layout-contracts`.

pub mod standard_window_layout_domain;

pub use standard_window_layout_domain::StandardWindowLayoutDomain;
