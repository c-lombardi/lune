//! What the window layout's rules give their callers.
//!
//! [`LayoutView`] is the layout as QML reads it, in the units the rules
//! produce; [`WindowLayoutDomain`] is what the API and the bridge ask about
//! it. The values are plain Rust, so the rules can be swapped or faked.
//!
//! One type (or trait) per file, re-exported here.

pub mod layout_view;
pub mod window_layout_domain;

pub use layout_view::LayoutView;
pub use window_layout_domain::WindowLayoutDomain;
