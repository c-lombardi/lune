/// A `Response` signal, as it came.
pub(super) struct Answer {
    pub(super) request: dbus::Path<'static>,
    pub(super) sender: String,
    pub(super) response: u32,
}
