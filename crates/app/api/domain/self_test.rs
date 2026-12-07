//! `--self-test`: what the QML scenario run reports and how it ends. Each
//! check is printed as it runs; the exit code is 0 when all of them passed, 1
//! when any failed, and 70 when the run didn't finish in time.

use std::io::Write;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::transport::contract::self_test::qobject;

/// How long the scripted run may take before the app gives up on it.
const DEADLINE: Duration = Duration::from_secs(45);

/// The run finished, so the watchdog has nothing to do.
static FINISHED: AtomicBool = AtomicBool::new(false);

pub struct SelfTestRust {
    pub(crate) enabled: bool,
    passed: i32,
    failed: i32,
}

impl Default for SelfTestRust {
    fn default() -> Self {
        Self {
            enabled: crate::config().self_test,
            passed: 0,
            failed: 0,
        }
    }
}

/// Starts the deadline for a scripted run, so a scenario that waits on
/// something that never happens exits instead of hanging a script. Does
/// nothing without `--self-test`.
pub fn watch() {
    if !crate::config().self_test {
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(DEADLINE);
        if FINISHED.load(Ordering::SeqCst) {
            return;
        }
        println!(
            "SELFTEST FAIL the run timed out after {} s",
            DEADLINE.as_secs()
        );
        let _ = std::io::stdout().flush();
        std::process::exit(70);
    });
}

impl cxx_qt::Initialize for qobject::SelfTest {
    fn initialize(self: Pin<&mut Self>) {
        if self.enabled {
            println!("SELFTEST start");
        }
    }
}

impl qobject::SelfTest {
    pub(crate) fn check(mut self: Pin<&mut Self>, name: &QString, ok: bool, detail: &QString) {
        let name = name.to_string();
        let detail = detail.to_string();
        let mut rust = self.as_mut().rust_mut();
        if ok {
            rust.passed += 1;
        } else {
            rust.failed += 1;
        }
        let verdict = if ok { "ok  " } else { "FAIL" };
        if detail.is_empty() {
            println!("SELFTEST {verdict} {name}");
        } else {
            println!("SELFTEST {verdict} {name}: {detail}");
        }
    }

    /// The exit code the QML side hands to `Qt.exit`: 0 when every check
    /// passed. Qt's own shutdown runs, so the library is saved and the
    /// process ends the way it does after any other quit.
    pub(crate) fn finish(self: Pin<&mut Self>) -> i32 {
        let passed = self.passed;
        let failed = self.failed;
        let verdict = if failed == 0 { "PASS" } else { "FAIL" };
        println!("SELFTEST {verdict} {passed} passed, {failed} failed");
        let _ = std::io::stdout().flush();
        FINISHED.store(true, Ordering::SeqCst);
        i32::from(failed != 0)
    }
}

#[cfg(test)]
impl SelfTestRust {
    pub(crate) fn tallies(&self) -> (i32, i32) {
        (self.passed, self.failed)
    }
}
