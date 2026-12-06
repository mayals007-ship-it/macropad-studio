use std::time::Duration;

use crate::config::Step;

pub trait ActionExecutor {
    fn execute(&self, step: &Step) -> Result<(), String>;
}

pub trait Sleeper {
    fn sleep_ms(&self, ms: u64);
}

pub struct StdSleeper;

impl Sleeper for StdSleeper {
    fn sleep_ms(&self, ms: u64) {
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(ms));
        }
    }
}
