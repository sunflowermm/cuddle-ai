use crate::{error::CoreError, task::Context};

/// 面向“编排/注册”的动态任务接口：用 String 作为通用输入/输出载体。
/// 上层可自行约定序列化格式（JSON/MsgPack/自定义 DSL 等）。
pub trait DynTask: Send + Sync {
  fn name(&self) -> &'static str;
  fn run(&self, ctx: &Context, input: String) -> Result<String, CoreError>;
}

#[derive(Default)]
pub struct Registry {
  tasks: Vec<Box<dyn DynTask>>,
}

impl Registry {
  pub fn new() -> Self {
    Self { tasks: Vec::new() }
  }

  pub fn register<T: DynTask + 'static>(&mut self, task: T) {
    self.tasks.push(Box::new(task));
  }

  pub fn get(&self, name: &str) -> Option<&dyn DynTask> {
    self.tasks
      .iter()
      .map(|t| t.as_ref())
      .find(|t| t.name() == name)
  }
}

/// 一个“温柔但可控”的最小编排器：按步骤串行执行，并把每步输出作为下一步输入。
pub struct Workflow {
  pub name: &'static str,
  pub steps: Vec<&'static str>,
}

impl Workflow {
  pub fn new(name: &'static str) -> Self {
    Self {
      name,
      steps: Vec::new(),
    }
  }

  pub fn then(mut self, step: &'static str) -> Self {
    self.steps.push(step);
    self
  }

  pub fn run(&self, reg: &Registry, ctx: &Context, mut input: String) -> Result<String, CoreError> {
    for &step in &self.steps {
      let task = reg
        .get(step)
        .ok_or_else(|| CoreError::new("E_NO_TASK", format!("workflow={} missing task={}", self.name, step)))?;
      input = task.run(ctx, input)?;
    }
    Ok(input)
  }
}

