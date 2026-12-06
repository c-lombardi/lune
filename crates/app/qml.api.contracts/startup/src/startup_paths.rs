use std::path::PathBuf;

/// What one launch works from, taken from the command line and the
/// environment once, by `config`, so startup reads neither.
#[derive(Clone, Debug)]
pub struct StartupPaths {
    pub db_path: PathBuf,
    pub window_state_path: PathBuf,
    /// Where a later launch asks this instance to come forward.
    pub instance_address: String,
    /// The launcher's activation token, passed on to that instance.
    pub activation_token: String,
    pub bench: bool,
}
