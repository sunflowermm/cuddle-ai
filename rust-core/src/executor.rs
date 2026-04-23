use crate::{
  error::CoreError,
  task::{Context, Task, TaskResult},
};
use std::time::Instant;

pub struct Executor;

impl Executor {
  pub fn run<T: Task>(task: &T, ctx: &Context, input: T::Input) -> TaskResult<T::Output> {
    let start = Instant::now();
    match task.run(ctx, input) {
      Ok(out) => TaskResult::success(task.name(), ctx.run_id.clone(), out, start.elapsed()),
      Err(e) => TaskResult::failure(task.name(), ctx.run_id.clone(), e, start.elapsed()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::task::Task;

  #[derive(Debug, Clone)]
  struct OkTask;

  impl Task for OkTask {
    type Input = ();
    type Output = &'static str;

    fn name(&self) -> &'static str {
      "ok"
    }

    fn run(&self, _ctx: &Context, _input: Self::Input) -> Result<Self::Output, CoreError> {
      Ok("done")
    }
  }

  #[test]
  fn executor_returns_structured_success() {
    let ctx = Context::new("test-1");
    let task = OkTask;
    let r = Executor::run(&task, &ctx, ());
    assert!(r.ok);
    assert_eq!(r.task, "ok");
    assert_eq!(r.run_id, "test-1");
    assert_eq!(r.output, Some("done"));
    assert!(r.error.is_none());
  }
}

