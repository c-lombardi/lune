pub(crate) struct Souvlaki {
    pub(crate) controls: ::souvlaki::MediaControls,
    /// Declared after `controls` so it is destroyed after them.
    #[cfg(windows)]
    pub(crate) _window: super::hidden_window::HiddenWindow,
}
