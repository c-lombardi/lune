/// The app already running on this library, which a second launch hands off to.
pub trait SecondInstance {
    /// Asks it to take focus, with the launcher's activation token.
    /// True when it answered.
    fn bring_forward(&self, address: &str, activation_token: &str) -> bool;
}
