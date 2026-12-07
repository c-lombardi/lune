//! What the `Library` API gives the QML bridge: one of the library's folders,
//! as `AddFolderDialog.qml`, `PreferencesDialog.qml`, `LeftOutDialog.qml`,
//! and `UnavailableDialog.qml` read it.
//!
//! [`FolderView`] lives in [`folder_view`].

pub mod folder_view;

pub use folder_view::FolderView;
