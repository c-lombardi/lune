//! The settings file, owned by the UI thread: the only place that writes it.
//! The `Preferences` QML singleton exposes the preferences; `LibraryManager`
//! saves the folder list the library thread reports.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use std::cell::RefCell;
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QStringList};
use lune_core::{
    PREAMP_DB, ReplayGainMode, SCROLL_SPEEDS, ScanMode, Settings, UNTAGGED_DB, clamp_db,
    clamp_scroll_speed, gain_source,
};
use lune_engine::OutputDevice;

use crate::format::qml_int;
use crate::property::set;
use crate::session;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        /// Clamped to `minScrollSpeed`..=`maxScrollSpeed`.
        #[qproperty(i32, scroll_speed, cxx_name = "scrollSpeed", READ, WRITE = set_scroll_speed, NOTIFY)]
        #[qproperty(i32, min_scroll_speed, cxx_name = "minScrollSpeed", READ, CONSTANT)]
        #[qproperty(i32, max_scroll_speed, cxx_name = "maxScrollSpeed", READ, CONSTANT)]
        #[qproperty(QString, error, READ, NOTIFY)]
        /// Empty when there is none.
        #[qproperty(QString, log_file, cxx_name = "logFile", READ, CONSTANT)]
        /// What `outputDevice` picks from: the system default first.
        #[qproperty(QStringList, output_devices, cxx_name = "outputDevices", READ, NOTIFY)]
        #[qproperty(i32, output_device, cxx_name = "outputDevice", READ, WRITE = set_output_device, NOTIFY)]
        #[qproperty(bool, gapless, READ, WRITE = set_gapless, NOTIFY)]
        /// What `replayGainMode` picks from.
        #[qproperty(
            QStringList,
            replaygain_modes,
            cxx_name = "replayGainModes",
            READ,
            CONSTANT
        )]
        #[qproperty(i32, replaygain_mode, cxx_name = "replayGainMode", READ, WRITE = set_replaygain_mode, NOTIFY)]
        /// Whether `replayGainMode` is one other than off.
        #[qproperty(bool, replaygain_on, cxx_name = "replayGainOn", READ, NOTIFY)]
        /// In dB, clamped to `minPreamp`..=`maxPreamp`.
        #[qproperty(f64, replaygain_preamp, cxx_name = "replayGainPreamp", READ, WRITE = set_replaygain_preamp, NOTIFY)]
        #[qproperty(f64, min_preamp, cxx_name = "minPreamp", READ, CONSTANT)]
        #[qproperty(f64, max_preamp, cxx_name = "maxPreamp", READ, CONSTANT)]
        /// In dB, clamped to `minUntagged`..=`maxUntagged`.
        #[qproperty(f64, replaygain_untagged, cxx_name = "replayGainUntagged", READ, WRITE = set_replaygain_untagged, NOTIFY)]
        #[qproperty(f64, min_untagged, cxx_name = "minUntagged", READ, CONSTANT)]
        #[qproperty(f64, max_untagged, cxx_name = "maxUntagged", READ, CONSTANT)]
        /// The startup scan is thorough; otherwise quick.
        #[qproperty(bool, thorough_startup_scan, cxx_name = "thoroughStartupScan", READ, WRITE = set_thorough_startup_scan, NOTIFY)]
        #[qproperty(bool, daily_thorough_scan, cxx_name = "dailyThoroughScan", READ, WRITE = set_daily_thorough_scan, NOTIFY)]
        type Preferences = super::PreferencesRust;
    }

    impl cxx_qt::Threading for Preferences {}
    impl cxx_qt::Initialize for Preferences {}

    unsafe extern "RustQt" {
        #[cxx_name = "setScrollSpeed"]
        fn set_scroll_speed(self: Pin<&mut Preferences>, speed: i32);

        #[cxx_name = "setOutputDevice"]
        fn set_output_device(self: Pin<&mut Preferences>, index: i32);

        #[cxx_name = "setGapless"]
        fn set_gapless(self: Pin<&mut Preferences>, gapless: bool);

        #[cxx_name = "setReplayGainMode"]
        fn set_replaygain_mode(self: Pin<&mut Preferences>, index: i32);

        #[cxx_name = "setReplayGainPreamp"]
        fn set_replaygain_preamp(self: Pin<&mut Preferences>, db: f64);

        #[cxx_name = "setReplayGainUntagged"]
        fn set_replaygain_untagged(self: Pin<&mut Preferences>, db: f64);

        #[cxx_name = "setThoroughStartupScan"]
        fn set_thorough_startup_scan(self: Pin<&mut Preferences>, thorough: bool);

        #[cxx_name = "setDailyThoroughScan"]
        fn set_daily_thorough_scan(self: Pin<&mut Preferences>, daily: bool);

        /// Lists the connected devices again, in the background (slow on
        /// some systems).
        #[qinvokable]
        #[cxx_name = "refreshOutputDevices"]
        fn refresh_output_devices(self: Pin<&mut Preferences>);

        #[qinvokable]
        #[cxx_name = "clearError"]
        fn clear_error(self: Pin<&mut Preferences>);
    }
}

pub struct PreferencesRust {
    scroll_speed: i32,
    min_scroll_speed: i32,
    max_scroll_speed: i32,
    error: QString,
    log_file: QString,
    output_devices: QStringList,
    output_device: i32,
    /// The device each of `output_devices` names; `None` is the default.
    output_ids: Vec<Option<String>>,
    gapless: bool,
    replaygain_modes: QStringList,
    replaygain_mode: i32,
    replaygain_on: bool,
    replaygain_preamp: f64,
    min_preamp: f64,
    max_preamp: f64,
    replaygain_untagged: f64,
    min_untagged: f64,
    max_untagged: f64,
    thorough_startup_scan: bool,
    daily_thorough_scan: bool,
    /// Only one listing runs at a time, so a sound server that never answers
    /// holds one thread rather than one per refresh.
    listing_outputs: bool,
}

impl Default for PreferencesRust {
    fn default() -> Self {
        Self {
            scroll_speed: with_store(|store| qml_int(store.settings().scroll_speed)),
            min_scroll_speed: qml_int(*SCROLL_SPEEDS.start()),
            max_scroll_speed: qml_int(*SCROLL_SPEEDS.end()),
            error: QString::default(),
            log_file: crate::logging::log_path()
                .map(|path| QString::from(&path.display().to_string()))
                .unwrap_or_default(),
            output_devices: QStringList::default(),
            output_device: 0,
            output_ids: Vec::new(),
            gapless: with_store(|store| store.settings().gapless),
            replaygain_modes: ReplayGainMode::ALL
                .iter()
                .map(|&mode| QString::from(mode_label(mode)))
                .collect(),
            replaygain_mode: with_store(|store| mode_index(store.settings().replaygain)),
            replaygain_on: with_store(|store| store.settings().replaygain != ReplayGainMode::Off),
            replaygain_preamp: with_store(|store| f64::from(store.settings().replaygain_preamp_db)),
            replaygain_untagged: with_store(|store| {
                f64::from(store.settings().replaygain_untagged_db)
            }),
            min_preamp: f64::from(*PREAMP_DB.start()),
            max_preamp: f64::from(*PREAMP_DB.end()),
            min_untagged: f64::from(*UNTAGGED_DB.start()),
            max_untagged: f64::from(*UNTAGGED_DB.end()),
            thorough_startup_scan: with_store(|store| {
                store.settings().startup_scan == ScanMode::Thorough
            }),
            daily_thorough_scan: with_store(|store| store.settings().daily_thorough_scan),
            listing_outputs: false,
        }
    }
}

impl cxx_qt::Initialize for qobject::Preferences {
    /// Lists the devices now, so the list is there when the dialog opens.
    fn initialize(self: Pin<&mut Self>) {
        self.refresh_output_devices();
    }
}

impl qobject::Preferences {
    fn set_scroll_speed(mut self: Pin<&mut Self>, speed: i32) {
        let speed = scroll_speed_from_qml(speed);
        let saved = with_store(|store| store.update(|s| s.set_scroll_speed(speed)));
        set!(self, scroll_speed, scroll_speed_changed, qml_int(speed));
        if let Err(message) = saved {
            set!(self, error, error_changed, QString::from(&message));
        }
    }

    fn set_output_device(mut self: Pin<&mut Self>, index: i32) {
        let Some(id) = usize::try_from(index)
            .ok()
            .and_then(|i| self.output_ids.get(i))
            .cloned()
        else {
            return;
        };
        let saved = save_setting(id, |s| &mut s.output_device);
        if index != self.output_device {
            set!(self, output_device, output_device_changed, index);
            session::output_device_changed();
        }
        self.show_save_error(saved);
    }

    fn set_gapless(mut self: Pin<&mut Self>, gapless: bool) {
        let saved = save_setting(gapless, |s| &mut s.gapless);
        if gapless != self.gapless {
            set!(self, gapless, gapless_changed, gapless);
            session::gapless_changed();
        }
        self.show_save_error(saved);
    }

    fn set_replaygain_mode(mut self: Pin<&mut Self>, index: i32) {
        let mode = ReplayGainMode::from_index(usize::try_from(index).unwrap_or(0));
        let saved = save_setting(mode, |s| &mut s.replaygain);
        let index = mode_index(mode);
        if index != self.replaygain_mode {
            set!(self, replaygain_mode, replaygain_mode_changed, index);
            let on = mode != ReplayGainMode::Off;
            set!(self, replaygain_on, replaygain_on_changed, on);
            replaygain_changed();
        }
        self.show_save_error(saved);
    }

    fn set_replaygain_preamp(mut self: Pin<&mut Self>, db: f64) {
        let db = db_from_qml(db, &PREAMP_DB);
        let saved = save_setting(db, |s| &mut s.replaygain_preamp_db);
        if f64::from(db) != self.replaygain_preamp {
            set!(
                self,
                replaygain_preamp,
                replaygain_preamp_changed,
                f64::from(db)
            );
            replaygain_changed();
        }
        self.show_save_error(saved);
    }

    fn set_replaygain_untagged(mut self: Pin<&mut Self>, db: f64) {
        let db = db_from_qml(db, &UNTAGGED_DB);
        let saved = save_setting(db, |s| &mut s.replaygain_untagged_db);
        if f64::from(db) != self.replaygain_untagged {
            set!(
                self,
                replaygain_untagged,
                replaygain_untagged_changed,
                f64::from(db)
            );
            replaygain_changed();
        }
        self.show_save_error(saved);
    }

    /// Takes effect at the next launch.
    fn set_thorough_startup_scan(mut self: Pin<&mut Self>, thorough: bool) {
        let mode = if thorough {
            ScanMode::Thorough
        } else {
            ScanMode::Quick
        };
        let saved = save_setting(mode, |s| &mut s.startup_scan);
        set!(
            self,
            thorough_startup_scan,
            thorough_startup_scan_changed,
            thorough
        );
        self.show_save_error(saved);
    }

    /// Takes effect at the next launch.
    fn set_daily_thorough_scan(mut self: Pin<&mut Self>, daily: bool) {
        let saved = save_setting(daily, |s| &mut s.daily_thorough_scan);
        set!(
            self,
            daily_thorough_scan,
            daily_thorough_scan_changed,
            daily
        );
        self.show_save_error(saved);
    }

    fn show_save_error(mut self: Pin<&mut Self>, saved: Result<(), String>) {
        if let Err(message) = saved {
            set!(self, error, error_changed, QString::from(&message));
        }
    }

    fn refresh_output_devices(mut self: Pin<&mut Self>) {
        if self.listing_outputs {
            return;
        }
        let qt_thread = self.qt_thread();
        let spawned = std::thread::Builder::new()
            .name("lune-output-devices".into())
            .spawn(move || {
                // The sound server's replies are parsed here, so a panic
                // mustn't keep `listing_outputs` set for good.
                let devices = std::panic::catch_unwind(lune_engine::output_devices)
                    .inspect_err(|_| tracing::error!("listing the audio outputs panicked"))
                    .ok();
                // An error means the object is gone (the app is quitting).
                let _ = qt_thread
                    .queue(move |preferences| preferences.show_output_devices(devices.as_deref()));
            });
        match spawned {
            Ok(_) => self.as_mut().rust_mut().listing_outputs = true,
            Err(err) => tracing::warn!(%err, "could not list the audio outputs"),
        }
    }

    /// `None` if the listing panicked: the devices shown stay.
    fn show_output_devices(mut self: Pin<&mut Self>, devices: Option<&[OutputDevice]>) {
        self.as_mut().rust_mut().listing_outputs = false;
        let Some(devices) = devices else {
            return;
        };
        let saved = with_store(|store| store.settings().output_device.clone());
        let (choices, chosen) = device_choices(devices, saved.as_deref());
        let labels: QStringList = choices
            .iter()
            .map(|(_, label)| QString::from(label))
            .collect();
        self.as_mut().rust_mut().output_ids = choices.into_iter().map(|(id, _)| id).collect();
        set!(self, output_devices, output_devices_changed, labels);
        let chosen = i32::try_from(chosen).unwrap_or(0);
        set!(self, output_device, output_device_changed, chosen);
    }

    fn clear_error(mut self: Pin<&mut Self>) {
        set!(self, error, error_changed, QString::default());
    }
}

/// The outputs to choose from, as (device id, label), and which one is
/// chosen. A saved device that isn't connected stays listed, so looking at
/// the list doesn't change the choice.
fn device_choices(
    devices: &[OutputDevice],
    saved: Option<&str>,
) -> (Vec<(Option<String>, String)>, usize) {
    let mut choices = vec![(None, "System Default".to_owned())];
    choices.extend(devices.iter().map(|d| (Some(d.id.clone()), d.name.clone())));
    if let Some(saved) = saved
        && !devices.iter().any(|d| d.id == saved)
    {
        choices.push((
            Some(saved.to_owned()),
            "Chosen Device (not connected)".to_owned(),
        ));
    }
    let chosen = choices
        .iter()
        .position(|(id, _)| id.as_deref() == saved)
        .unwrap_or(0);
    (choices, chosen)
}

/// Sets the setting `field` picks to `value`, saving if it changed.
fn save_setting<T: PartialEq>(
    value: T,
    field: impl FnOnce(&mut Settings) -> &mut T,
) -> Result<(), String> {
    with_store(|store| {
        store.update(|settings| {
            let field = field(settings);
            let changed = *field != value;
            *field = value;
            changed
        })
    })
}

fn scroll_speed_from_qml(speed: i32) -> u32 {
    clamp_scroll_speed(u32::try_from(speed).unwrap_or(0))
}

/// The settings and the file they are saved in.
pub struct Store {
    path: PathBuf,
    settings: Settings,
    /// The file exists but couldn't be read, so `settings` are the defaults
    /// and saving them would replace the user's folders with none.
    unreadable: bool,
    /// The settings came from (or have been saved to) the file.
    from_file: bool,
    load_error: Option<String>,
}

impl Store {
    pub fn load(path: PathBuf) -> Self {
        let (settings, unreadable, from_file, load_error) = match Settings::load(&path) {
            Ok(Some(settings)) => (settings, false, true, None),
            Ok(None) => (Settings::default(), false, false, None),
            Err(err) => {
                let message = format!("{err}. The library folders are not loaded.");
                tracing::error!("{message}");
                (Settings::default(), true, false, Some(message))
            }
        };
        Self {
            path,
            settings,
            unreadable,
            from_file,
            load_error,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The folders to prune the library to, or `None` without a settings
    /// file to go by: the DB may then hold a library built with lune-cli, and
    /// only a file the user (or the app) wrote decides what to drop.
    pub fn startup_folders(&self) -> Option<Vec<PathBuf>> {
        (self.from_file && self.settings.folders_listed)
            .then(|| self.settings.library_folders.clone())
    }

    /// Why the file couldn't be read, once.
    pub fn take_load_error(&mut self) -> Option<String> {
        self.load_error.take()
    }

    /// Applies `change`, which returns whether it changed anything, and saves
    /// if it did. The change is kept even when it can't be saved.
    pub fn update(&mut self, change: impl FnOnce(&mut Settings) -> bool) -> Result<(), String> {
        if !change(&mut self.settings) {
            return Ok(());
        }
        let saved = if self.unreadable {
            Err(format!(
                "The settings were not saved, because {} could not be read. Fix it and restart Lune.",
                self.path.display()
            ))
        } else {
            self.settings
                .save(&self.path)
                .map_err(|err| format!("Could not save the settings: {err}"))
        };
        match &saved {
            Ok(()) => self.from_file = true,
            Err(message) => tracing::error!("{message}"),
        }
        saved
    }
}

thread_local! {
    // Loaded on first use. Callers don't call into Qt while it is borrowed.
    static STORE: RefCell<Option<Store>> = const { RefCell::new(None) };
}

fn db_from_qml(db: f64, range: &RangeInclusive<f32>) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "QML's number; the range is small"
    )]
    clamp_db(db as f32, range)
}

fn mode_label(mode: ReplayGainMode) -> &'static str {
    match mode {
        ReplayGainMode::Off => "Off",
        ReplayGainMode::Track => "Track gain",
        ReplayGainMode::Album => "Album gain",
        ReplayGainMode::ByOrder => "By playback order",
    }
}

fn mode_index(mode: ReplayGainMode) -> i32 {
    i32::try_from(mode.index()).unwrap_or(0)
}

/// After a ReplayGain setting changed: entries are made with the new gains,
/// and the player is told.
fn replaygain_changed() {
    session::set_gain_source(with_store(|store| gain_source(store.settings())));
    session::replaygain_changed();
}

/// Loading the settings installs the gain source they ask for, so every
/// entry, made once the settings are known, plays at it.
pub fn with_store<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    STORE.with_borrow_mut(|store| {
        f(store.get_or_insert_with(|| {
            let store = Store::load(crate::config().config_path.clone());
            session::set_gain_source(gain_source(store.settings()));
            store
        }))
    })
}

#[cfg(test)]
#[path = "tests/preferences_test.rs"]
mod tests;
