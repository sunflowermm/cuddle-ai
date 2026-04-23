use cuddle_ai_core::{
  config::CoreConfig,
  dyn_task::{DynTask, Registry, Workflow},
  error::CoreError,
  executor::Executor,
  task::{Context, Task},
};

#[derive(Debug, Clone)]
struct HelloTask;

impl Task for HelloTask {
  type Input = String;
  type Output = String;

  fn name(&self) -> &'static str {
    "hello"
  }

  fn run(&self, _ctx: &Context, input: Self::Input) -> Result<Self::Output, CoreError> {
    if input.trim().is_empty() {
      return Err(CoreError::new("E_INPUT", "input 不能为空"));
    }
    Ok(format!("Hello, {}!", input.trim()))
  }
}

fn main() {
  let cfg = CoreConfig::default();
  let ctx = Context::new("local-1");

  // 1) 泛型任务（强类型）
  let hello = HelloTask;
  let result = Executor::run(&hello, &ctx, "Rust".to_string());

  // 2) 动态任务（可注册/可编排）
  #[derive(Debug)]
  struct BabyPrefix;

  impl DynTask for BabyPrefix {
    fn name(&self) -> &'static str {
      "baby_prefix"
    }

    fn run(&self, _ctx: &Context, input: String) -> Result<String, CoreError> {
      Ok(format!("宝贝AI：{}", input))
    }
  }

  #[derive(Debug)]
  struct WarmTrim;

  impl DynTask for WarmTrim {
    fn name(&self) -> &'static str {
      "warm_trim"
    }

    fn run(&self, _ctx: &Context, input: String) -> Result<String, CoreError> {
      Ok(input.trim().to_string())
    }
  }

  let mut reg = Registry::new();
  reg.register(WarmTrim);
  reg.register(BabyPrefix);

  let wf = Workflow::new("demo").then("warm_trim").then("baby_prefix");
  let out = wf.run(&reg, &ctx, "  你好  ".to_string());

  println!("app={} typed={:?} workflow={:?}", cfg.app_name, result, out);
}

