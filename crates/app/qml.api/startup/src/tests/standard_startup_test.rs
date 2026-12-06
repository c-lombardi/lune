use std::any::Any;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use api_startup_contracts::{
    LibraryLock, LockError, Outcome, Preparation, SecondInstance, Shutdown, StartupApi,
    StartupError, StartupPaths, Ui,
};

use crate::standard_startup::StandardStartup;

type Calls = Rc<RefCell<Vec<&'static str>>>;

struct Taken(Calls);
impl LibraryLock for Taken {
    fn lock(&self, _db_path: &Path) -> Result<Box<dyn Any>, LockError> {
        self.0.borrow_mut().push("lock");
        Ok(Box::new(()))
    }
}

struct Held(Calls);
impl LibraryLock for Held {
    fn lock(&self, _db_path: &Path) -> Result<Box<dyn Any>, LockError> {
        self.0.borrow_mut().push("lock");
        Err(LockError::InUse)
    }
}

struct Broken;
impl LibraryLock for Broken {
    fn lock(&self, _db_path: &Path) -> Result<Box<dyn Any>, LockError> {
        Err(LockError::Failed("no".to_owned()))
    }
}

struct Second {
    calls: Calls,
    answers: bool,
}
impl SecondInstance for Second {
    fn bring_forward(&self, _address: &str, _activation_token: &str) -> bool {
        self.calls.borrow_mut().push("forward");
        self.answers
    }
}

struct Wiring(Calls);
impl Preparation for Wiring {
    fn open_session(&self, _paths: &StartupPaths) {
        self.0.borrow_mut().push("session");
    }
    fn compose_apis(&self) -> Result<(), String> {
        self.0.borrow_mut().push("compose");
        Ok(())
    }
    fn prepare_platform(&self) {
        self.0.borrow_mut().push("platform");
    }
}

struct FailingWiring;
impl Preparation for FailingWiring {
    fn open_session(&self, _paths: &StartupPaths) {}
    fn compose_apis(&self) -> Result<(), String> {
        Err("config was read".to_owned())
    }
    fn prepare_platform(&self) {}
}

struct Qt {
    calls: Calls,
    code: i32,
}
impl Ui for Qt {
    fn run(&self, _instance_address: &str) -> Result<i32, String> {
        self.calls.borrow_mut().push("qt");
        Ok(self.code)
    }
}

struct Session {
    calls: Calls,
    open: bool,
}
impl Shutdown for Session {
    fn catalog_open(&self) -> bool {
        self.calls.borrow_mut().push("catalog");
        self.open
    }
    fn save_cursor(&self) {
        self.calls.borrow_mut().push("save");
    }
    fn finish_saving(&self) {
        self.calls.borrow_mut().push("finish");
    }
}

fn paths() -> StartupPaths {
    StartupPaths {
        db_path: "library.db".into(),
        window_state_path: "window.json".into(),
        instance_address: "lune-test".to_owned(),
        activation_token: String::new(),
        bench: false,
    }
}

fn startup(
    calls: &Calls,
    lock: Box<dyn LibraryLock>,
    answers: bool,
    preparation: Box<dyn Preparation>,
    code: i32,
    open: bool,
) -> StandardStartup {
    StandardStartup::new(
        lock,
        Box::new(Second {
            calls: calls.clone(),
            answers,
        }),
        preparation,
        Box::new(Qt {
            calls: calls.clone(),
            code,
        }),
        Box::new(Session {
            calls: calls.clone(),
            open,
        }),
    )
}

#[test]
fn a_launch_takes_the_library_first_and_saves_on_exit() {
    let calls = Calls::default();
    let mut app = startup(
        &calls,
        Box::new(Taken(calls.clone())),
        true,
        Box::new(Wiring(calls.clone())),
        0,
        true,
    );

    assert_eq!(app.run(&paths()).unwrap(), Outcome::Running);
    assert_eq!(
        *calls.borrow(),
        [
            "lock", "session", "compose", "platform", "qt", "catalog", "save", "finish"
        ]
    );
}

#[test]
fn an_unopened_library_does_not_have_its_empty_queue_saved() {
    let calls = Calls::default();
    let mut app = startup(
        &calls,
        Box::new(Taken(calls.clone())),
        true,
        Box::new(Wiring(calls.clone())),
        0,
        false,
    );

    app.run(&paths()).unwrap();

    assert_eq!(calls.borrow().last().copied(), Some("finish"));
    assert!(!calls.borrow().contains(&"save"));
}

#[test]
fn a_held_library_hands_off_and_starts_nothing() {
    let answered = Calls::default();
    let outcome = startup(
        &answered,
        Box::new(Held(answered.clone())),
        true,
        Box::new(Wiring(answered.clone())),
        0,
        true,
    )
    .run(&paths())
    .unwrap();
    assert_eq!(outcome, Outcome::Forwarded { acknowledged: true });
    assert_eq!(*answered.borrow(), ["lock", "forward"]);

    let silent = Calls::default();
    let outcome = startup(
        &silent,
        Box::new(Held(silent.clone())),
        false,
        Box::new(Wiring(silent.clone())),
        0,
        true,
    )
    .run(&paths())
    .unwrap();
    assert_eq!(
        outcome,
        Outcome::Forwarded {
            acknowledged: false
        }
    );
}

#[test]
fn a_lock_that_fails_for_another_reason_stops_the_launch() {
    let calls = Calls::default();
    let mut app = startup(
        &calls,
        Box::new(Broken),
        true,
        Box::new(Wiring(calls.clone())),
        0,
        true,
    );

    assert!(matches!(app.run(&paths()), Err(StartupError::Lock(_))));
    assert!(calls.borrow().is_empty());
}

#[test]
fn wiring_that_fails_never_starts_qt() {
    let calls = Calls::default();
    let mut app = startup(
        &calls,
        Box::new(Taken(calls.clone())),
        true,
        Box::new(FailingWiring),
        0,
        true,
    );

    assert!(matches!(app.run(&paths()), Err(StartupError::Wiring(_))));
    assert_eq!(*calls.borrow(), ["lock"]);
}

#[test]
fn a_nonzero_exit_code_is_an_error_after_saving() {
    let calls = Calls::default();
    let mut app = startup(
        &calls,
        Box::new(Taken(calls.clone())),
        true,
        Box::new(Wiring(calls.clone())),
        2,
        true,
    );

    assert!(matches!(app.run(&paths()), Err(StartupError::EventLoop(2))));
    assert!(calls.borrow().contains(&"finish"));
}
