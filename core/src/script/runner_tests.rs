use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::config::{Concurrency, Script, Shell, Step};

use super::executor::{ActionExecutor, Sleeper};
use super::runner::{RunError, Runner};

struct FakeExecutor {
    seen: Arc<Mutex<Vec<String>>>,
}

impl ActionExecutor for FakeExecutor {
    fn execute(&self, step: &Step) -> Result<(), String> {
        self.seen.lock().unwrap().push(format!("{step:?}"));
        if matches!(step, Step::RunCommand { command, .. } if command == "fail") {
            return Err("boom".into());
        }
        Ok(())
    }
}

struct FakeSleeper {
    slept: Arc<Mutex<Vec<u64>>>,
}

impl Sleeper for FakeSleeper {
    fn sleep_ms(&self, ms: u64) {
        self.slept.lock().unwrap().push(ms);
    }
}

fn mk_script(steps: Vec<Step>) -> Script {
    Script {
        id: "s".into(),
        name: "Тест".into(),
        concurrency: Concurrency::Inherit,
        steps,
    }
}

fn mk_runner(
    seen: Arc<Mutex<Vec<String>>>,
    slept: Arc<Mutex<Vec<u64>>>,
    cancel: Arc<AtomicBool>,
) -> Runner {
    Runner::new(
        Box::new(FakeExecutor { seen }),
        Box::new(FakeSleeper { slept }),
        cancel,
    )
}

#[test]
fn runs_steps_in_order_and_sleeps_after() {
    let seen = Arc::new(Mutex::new(vec![]));
    let slept = Arc::new(Mutex::new(vec![]));
    let runner = mk_runner(seen.clone(), slept.clone(), Arc::new(AtomicBool::new(false)));
    let script = mk_script(vec![
        Step::Delay { ms: 0 },
        Step::Launch {
            path: "notepad.exe".into(),
            args: vec![],
            delay_after: 300,
        },
        Step::Hotkey {
            key: "m".into(),
            modifiers: vec!["ctrl".into()],
            delay_after: 0,
        },
    ]);

    let report = runner.run(&script).unwrap();
    assert_eq!(report.executed, 3);
    assert_eq!(seen.lock().unwrap().len(), 3);
    assert_eq!(*slept.lock().unwrap(), vec![300]);
}

#[test]
fn stops_on_first_error() {
    let seen = Arc::new(Mutex::new(vec![]));
    let runner = mk_runner(
        seen.clone(),
        Arc::new(Mutex::new(vec![])),
        Arc::new(AtomicBool::new(false)),
    );
    let script = mk_script(vec![
        Step::Launch {
            path: "ok".into(),
            args: vec![],
            delay_after: 0,
        },
        Step::RunCommand {
            command: "fail".into(),
            shell: Shell::Cmd,
            wait: true,
            delay_after: 0,
        },
        Step::Launch {
            path: "never".into(),
            args: vec![],
            delay_after: 0,
        },
    ]);

    let error = runner.run(&script).unwrap_err();
    assert!(matches!(error, RunError::StepFailed { index: 1, .. }));
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[test]
fn cancellation_stops_before_any_step() {
    let cancel = Arc::new(AtomicBool::new(true));
    let seen = Arc::new(Mutex::new(vec![]));
    let runner = mk_runner(
        seen.clone(),
        Arc::new(Mutex::new(vec![])),
        cancel,
    );

    let result = runner.run(&mk_script(vec![Step::Delay { ms: 0 }]));
    assert!(matches!(result, Err(RunError::Cancelled)));
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn cancellation_between_steps_reports_skipped() {
    struct CancelAfterFirst {
        cancel: Arc<AtomicBool>,
        seen: Arc<Mutex<Vec<String>>>,
    }

    impl ActionExecutor for CancelAfterFirst {
        fn execute(&self, step: &Step) -> Result<(), String> {
            self.seen.lock().unwrap().push(format!("{step:?}"));
            self.cancel.store(true, Ordering::SeqCst);
            Ok(())
        }
    }

    let cancel = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(Mutex::new(vec![]));
    let runner = Runner::new(
        Box::new(CancelAfterFirst {
            cancel: cancel.clone(),
            seen: seen.clone(),
        }),
        Box::new(FakeSleeper {
            slept: Arc::new(Mutex::new(vec![])),
        }),
        cancel,
    );

    let script = mk_script(vec![
        Step::Launch {
            path: "one".into(),
            args: vec![],
            delay_after: 0,
        },
        Step::Launch {
            path: "two".into(),
            args: vec![],
            delay_after: 0,
        },
    ]);

    assert!(matches!(runner.run(&script), Err(RunError::Cancelled)));
    assert_eq!(seen.lock().unwrap().len(), 1);
}
