//! Startup: the slice behind `fn main`, which only parses the command line
//! and calls [`run`].
//!
//! No QML file uses it — it is not an object QML creates, but the composition
//! root for the launch itself. The order the launch happens in lives in
//! `api-startup`; this module is the app's implementation of its ports, so
//! everything Qt- or platform-specific is here and nowhere below.

use std::any::Any;
use std::path::Path;

use api_startup::StandardStartup;
use api_startup_contracts::{
    LibraryLock, LockError, Outcome, Preparation, SecondInstance, Shutdown, StartupApi,
    StartupPaths, Ui,
};
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

use crate::api;
use crate::config::{self, Config};

const MAIN_QML: &str = "qrc:/qt/qml/com/lune/player/qml/main.qml";

/// Runs one launch to its end: either the app runs until it quits, or another
/// instance takes over.
pub fn run(config: Config) -> anyhow::Result<()> {
    let paths = StartupPaths {
        db_path: config.db_path.clone(),
        window_state_path: config.window_state_path.clone(),
        instance_address: config.instance_address.clone(),
        activation_token: config.activation_token.clone(),
        bench: config.bench,
    };
    let mut startup = StandardStartup::new(
        Box::new(CoreLock),
        Box::new(RunningApp),
        Box::new(Wiring { config }),
        Box::new(QtUi),
        Box::new(SessionShutdown),
    );
    match startup.run(&paths)? {
        Outcome::Running => Ok(()),
        Outcome::Forwarded { acknowledged: true } => {
            tracing::warn!("another Lune has the library open; brought its window forward");
            Ok(())
        }
        Outcome::Forwarded {
            acknowledged: false,
        } => {
            tracing::warn!("another Lune has the library open but didn't answer; quitting");
            Ok(())
        }
    }
}

struct CoreLock;
impl LibraryLock for CoreLock {
    fn lock(&self, db_path: &Path) -> Result<Box<dyn Any>, LockError> {
        match lune_core::lock_library(db_path) {
            Ok(lock) => Ok(Box::new(lock)),
            Err(lune_core::CoreError::LibraryInUse(_)) => Err(LockError::InUse),
            Err(err) => Err(LockError::Failed(err.to_string())),
        }
    }
}

struct RunningApp;
impl SecondInstance for RunningApp {
    fn bring_forward(&self, address: &str, activation_token: &str) -> bool {
        api::domain::data::platform::single_instance::bring_running_forward(
            address,
            activation_token,
        )
    }
}

/// The app's side of startup, before Qt exists.
struct Wiring {
    config: Config,
}

impl Preparation for Wiring {
    fn open_session(&self, paths: &StartupPaths) {
        api::domain::session::init(api::domain::session::Paths {
            window_state_path: paths.window_state_path.clone(),
            bench: paths.bench,
        });
    }

    fn compose_apis(&self) -> Result<(), String> {
        // The composition roots for the objects QML does not create itself.
        api::grouping_bar::init(&self.config.window_state_path);
        api::queue::init();
        config::set(self.config.clone()).map_err(|err| err.to_string())
    }

    fn prepare_platform(&self) {
        #[cfg(target_os = "linux")]
        lune_pulse_cookie::ensure();
    }
}

/// Qt: the application, its style, the engine and the QML it loads, the
/// instance listening once that QML is up, then the event loop.
struct QtUi;
impl Ui for QtUi {
    fn run(&self, instance_address: &str) -> Result<i32, String> {
        api::self_test::watch();
        let mut app = QGuiApplication::new();
        let Some(app_ref) = app.as_mut() else {
            return Err("failed to create the Qt application".to_owned());
        };
        app_ref.set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
        // Fusion everywhere, so the app looks and behaves the same on every
        // platform and follows the system palette, dark mode included. The
        // platform styles don't: KDE's can't load the icons in our QML module
        // and runs menu shortcuts into their text, Windows' draw their own
        // light or dark controls under the app's palette-tinted text and
        // backgrounds, and macOS's can't be restyled. This takes precedence
        // over Qt's QT_QUICK_CONTROLS_STYLE.
        cxx_qt_lib::QQuickStyle::set_style(&QString::from("Fusion"));
        api::domain::data::platform::desktop_entry::register();

        let mut engine = QQmlApplicationEngine::new();
        let Some(mut engine_ref) = engine.as_mut() else {
            return Err("failed to create the QML engine".to_owned());
        };
        engine_ref
            .as_mut()
            .on_object_creation_failed(|_, url| {
                tracing::error!("failed to load QML: {url}");
                std::process::exit(1);
            })
            .release();
        engine_ref.load(&QUrl::from(MAIN_QML));
        api::domain::data::platform::color_scheme::apply(api::preferences::with_store(|store| {
            store.settings().color_scheme
        }));
        api::domain::data::platform::single_instance::listen(instance_address);

        // `set_application_version` took the first pin, so the loop borrows again.
        let Some(app_ref) = app.as_mut() else {
            return Err("failed to create the Qt application".to_owned());
        };
        Ok(app_ref.exec())
    }
}

struct SessionShutdown;
impl Shutdown for SessionShutdown {
    fn catalog_open(&self) -> bool {
        api::domain::session::catalog().is_some()
    }

    fn save_cursor(&self) {
        api::domain::session::save(api::domain::session::Save::Cursor);
    }

    fn finish_saving(&self) {
        api::domain::session::finish_saving();
    }
}
