pub mod clipboard;
pub mod color_scheme;
pub mod desktop_entry;
pub mod single_instance;

pub mod file_manager {
    //! Showing a file in the system file manager, in `domain-data-platform`.
    pub use domain_data_platform::file_manager::*;
}

pub mod media_controls {
    //! Media keys and the OS Now Playing display, in `domain-data-platform`.
    pub use domain_data_platform::media_controls::*;
}
