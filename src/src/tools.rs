use std::path::PathBuf;

use serde_json::Value;

pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: Value,
}

pub struct Toolbox {
    pub database: PathBuf,
    pub exchange_id: i32,
}

pub fn all() -> Vec<Tool> {
    vec![Tool {
        name: "list_subjects",
        description: "List the student's subjects.",
        parameters: serde_json::json!({ "type": "object", "properties": {} }),
    }]
}

impl Toolbox {
    pub fn call(&self, name: &str, _arguments: &Value) -> Result<String, String> {
        match name {
            "list_subjects" => Ok("1: Linear Algebra".to_owned()),
            _ => Err(format!("There is no tool called {name}.")),
        }
    }
}
