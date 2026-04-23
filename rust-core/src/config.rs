#[derive(Debug, Clone)]
pub struct CoreConfig {
  pub app_name: String,
}

impl Default for CoreConfig {
  fn default() -> Self {
    Self {
      app_name: "cuddleai".to_string(),
    }
  }
}

