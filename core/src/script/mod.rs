pub use crate::config::validate_script;
pub use crate::config::{Concurrency, Script, Shell, Step};
pub use executor::{ActionExecutor, Sleeper, StdSleeper};
pub use runner::{RunError, RunReport, Runner};

pub mod executor;
pub mod runner;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartDecision {
    Start,
    Restart,
    Ignore,
}

pub fn concurrency_decision(policy: Concurrency, running: bool) -> StartDecision {
    if !running {
        return StartDecision::Start;
    }
    match policy {
        Concurrency::Ignore => StartDecision::Ignore,
        Concurrency::Restart | Concurrency::Inherit => StartDecision::Restart,
    }
}

#[cfg(test)]
mod runner_tests;
#[cfg(test)]
mod tests;
