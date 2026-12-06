use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use thiserror::Error;

use crate::config::Script;

use super::executor::{ActionExecutor, Sleeper};

#[derive(Debug, Error)]
pub enum RunError {
    #[error("выполнение отменено")]
    Cancelled,
    #[error("шаг {index}: {message}")]
    StepFailed { index: usize, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunReport {
    pub executed: usize,
    pub skipped: usize,
}

pub struct Runner {
    executor: Box<dyn ActionExecutor>,
    sleeper: Box<dyn Sleeper>,
    cancel: Arc<AtomicBool>,
}

impl Runner {
    pub fn new(
        executor: Box<dyn ActionExecutor>,
        sleeper: Box<dyn Sleeper>,
        cancel: Arc<AtomicBool>,
    ) -> Self {
        Self {
            executor,
            sleeper,
            cancel,
        }
    }

    pub fn run(&self, script: &Script) -> Result<RunReport, RunError> {
        let total = script.steps.len();
        let mut executed = 0;

        for (index, step) in script.steps.iter().enumerate() {
            if self.cancel.load(Ordering::SeqCst) {
                return Err(RunError::Cancelled);
            }

            self.executor
                .execute(step)
                .map_err(|message| RunError::StepFailed { index, message })?;
            executed += 1;

            let delay = step.delay_after();
            if delay > 0 {
                self.sleeper.sleep_ms(delay);
            }
        }

        Ok(RunReport {
            executed,
            skipped: total.saturating_sub(executed),
        })
    }
}
