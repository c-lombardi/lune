/// The Qt half of a launch: the application, its style, the engine and the
/// QML it loads, the event loop, and the instance listening once the QML is up.
pub trait Ui {
    /// Runs the app until it quits, and returns Qt's exit code.
    fn run(&self, instance_address: &str) -> Result<i32, String>;
}
