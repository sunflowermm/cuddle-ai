use crate::error::CoreError;
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone)]
pub struct Context {
  pub run_id: String,
  pub started_at: SystemTime,
}

impl Context {
  pub fn new(run_id: impl Into<String>) -> Self {
    Self {
      run_id: run_id.into(),
      started_at: SystemTime::now(),
    }
  }
}

pub trait Task {
  type Input;
  type Output;

  fn name(&self) -> &'static str;
  fn run(&self, ctx: &Context, input: Self::Input) -> Result<Self::Output, CoreError>;
}

#[derive(Debug, Clone)]
pub struct TaskResult<T> {
  pub task: &'static str,
  pub run_id: String,
  pub ok: bool,
  pub output: Option<T>,
  pub error: Option<CoreError>,
  pub took: Duration,
}

impl<T> TaskResult<T> {
  pub fn success(task: &'static str, run_id: String, output: T, took: Duration) -> Self {
    Self {
      task,
      run_id,
      ok: true,
      output: Some(output),
      error: None,
      took,
    }
  }

  pub fn failure(task: &'static str, run_id: String, error: CoreError, took: Duration) -> Self {
    Self {
      task,
      run_id,
      ok: false,
      output: None,
      error: Some(error),
      took,
    }
  }
}

