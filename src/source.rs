//! What Scout asks, answered by the apps Patina links: the same JSON their command lines print, in
//! this process. Scout knows none of their code; this is where the suite hands it over.

use scout::source::{self, Source};
use serde_json::Value;

pub struct Apps;

fn parse(out: Result<String, String>) -> Result<Value, String> {
    serde_json::from_str(&out?).map_err(|e| e.to_string())
}

impl Source for Apps {
    fn startup(&self) -> Result<Value, String> {
        parse(ignition::cli::output(&source::startup_args()))
    }
    fn processes(&self) -> Result<Value, String> {
        parse(redline::cli::output(&source::processes_args()))
    }
    fn process(&self, pid: i32) -> Result<Value, String> {
        parse(redline::cli::output(&source::process_args(pid)))
    }
    fn connections(&self) -> Result<Value, String> {
        parse(relay::cli::output(&source::connections_args()))
    }
}
