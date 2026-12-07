/// How a launch ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// This process took the library and ran the app until it quit.
    Running,
    /// Another instance had the library; this one handed off and exited.
    /// `acknowledged` is whether that instance answered.
    Forwarded { acknowledged: bool },
}
