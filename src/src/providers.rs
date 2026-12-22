pub mod mcp;

use crate::tools::Toolbox;

pub struct Turn {
    pub question: String,
    pub answer: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Teaching,
    Quick,
}

pub struct Request {
    pub instructions: String,
    pub earlier: Vec<Turn>,
    pub question: String,
    pub fit: Fit,
}

pub struct Reply {
    pub agent_name: String,
    pub answer: String,
}

pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub needs_key: bool,
}

pub const PROVIDERS: &[Provider] = &[];

#[derive(Default)]
pub struct Router {}

impl Router {
    pub fn reply(
        &self,
        _agent_ids: &[String],
        _request: &Request,
        _toolbox: &Toolbox,
    ) -> Result<Reply, String> {
        Err("No provider could answer.".to_owned())
    }
}

pub fn connect(_provider_id: &str, _api_key: Option<&str>) -> Result<(), String> {
    Ok(())
}

pub fn disconnect(_provider_id: &str) -> Result<(), String> {
    Ok(())
}
