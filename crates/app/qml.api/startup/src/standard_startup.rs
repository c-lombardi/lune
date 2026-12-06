use api_startup_contracts::{
    LibraryLock, LockError, Outcome, Preparation, SecondInstance, Shutdown, StartupApi,
    StartupError, StartupPaths, Ui,
};

/// One launch: take the library, hand off if another instance has it, wire
/// the app, run Qt, then save.
///
/// The library guard is held for the whole launch, so a second process sees
/// the library as taken until this one has saved and exited.
pub struct StandardStartup {
    lock: Box<dyn LibraryLock>,
    second_instance: Box<dyn SecondInstance>,
    preparation: Box<dyn Preparation>,
    ui: Box<dyn Ui>,
    shutdown: Box<dyn Shutdown>,
}

impl StandardStartup {
    pub fn new(
        lock: Box<dyn LibraryLock>,
        second_instance: Box<dyn SecondInstance>,
        preparation: Box<dyn Preparation>,
        ui: Box<dyn Ui>,
        shutdown: Box<dyn Shutdown>,
    ) -> Self {
        Self {
            lock,
            second_instance,
            preparation,
            ui,
            shutdown,
        }
    }
}

impl StartupApi for StandardStartup {
    fn run(&mut self, paths: &StartupPaths) -> Result<Outcome, StartupError> {
        let _guard = match self.lock.lock(&paths.db_path) {
            Ok(guard) => guard,
            Err(LockError::InUse) => {
                let acknowledged = self
                    .second_instance
                    .bring_forward(&paths.instance_address, &paths.activation_token);
                return Ok(Outcome::Forwarded { acknowledged });
            }
            Err(err) => return Err(StartupError::Lock(err)),
        };
        self.preparation.open_session(paths);
        self.preparation
            .compose_apis()
            .map_err(StartupError::Wiring)?;
        self.preparation.prepare_platform();
        let code = self
            .ui
            .run(&paths.instance_address)
            .map_err(StartupError::Ui)?;
        // Before the library loads, the queue in memory is empty, not the saved one.
        if self.shutdown.catalog_open() {
            self.shutdown.save_cursor();
        }
        self.shutdown.finish_saving();
        if code != 0 {
            return Err(StartupError::EventLoop(code));
        }
        Ok(Outcome::Running)
    }
}

#[cfg(test)]
#[path = "tests/standard_startup_test.rs"]
mod tests;
