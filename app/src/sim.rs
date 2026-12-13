use crate::settings::InstalledPlugin;
use rhai::{Engine, Scope};
use serde::Serialize;
use std::fs;

#[derive(Clone, Serialize)]
pub struct Event {
    pub time_ms: u64,
    pub source: String,
    pub message: String,
}

#[derive(Clone, Serialize)]
pub struct Simulator {
    pub model: String,
    pub now_ms: u64,
    pub battery_percent: u8,
    pub events: Vec<Event>,
}

impl Default for Simulator {
    fn default() -> Self {
        Self {
            model: "ZV901".into(),
            now_ms: 0,
            battery_percent: 100,
            events: Vec::new(),
        }
    }
}

impl Simulator {
    pub fn log(&mut self, source: &str, message: impl Into<String>) {
        self.events.push(Event {
            time_ms: self.now_ms,
            source: source.into(),
            message: message.into(),
        });
        if self.events.len() > 200 {
            self.events.remove(0);
        }
    }

    pub fn advance(&mut self, amount_ms: u64, plugins: &[InstalledPlugin]) {
        self.now_ms = self.now_ms.saturating_add(amount_ms);
        self.log("simulator", format!("Advanced time by {amount_ms} ms"));
        for plugin in plugins {
            self.run_plugin(plugin, "clock.advanced");
        }
    }

    pub fn run_plugin(&mut self, plugin: &InstalledPlugin, event: &str) {
        if !plugin.models.is_empty() && !plugin.models.contains(&self.model) {
            return;
        }
        let Ok(script) = fs::read_to_string(&plugin.path) else {
            self.log(&plugin.name, "Plugin file is missing");
            return;
        };
        let mut engine = Engine::new();
        engine.set_max_operations(50_000);
        engine.set_max_expr_depths(32, 16);
        let Ok(ast) = engine.compile(&script) else {
            self.log(&plugin.name, "Plugin could not compile");
            return;
        };
        let result = engine.call_fn::<String>(
            &mut Scope::new(),
            &ast,
            "on_event",
            (event.to_owned(), self.now_ms as i64),
        );
        match result {
            Ok(message) => self.log(&plugin.name, message),
            Err(error) => self.log(&plugin.name, format!("Plugin error: {error}")),
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    #[test]
    fn time_and_reset_are_deterministic() {
        let mut sim = Simulator::default();
        sim.advance(100, &[]);
        assert_eq!(sim.now_ms, 100);
        sim.reset();
        assert_eq!(sim.now_ms, 0);
    }
    #[test]
    fn example_plugin_emits_heartbeat() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/heartbeat.rhai");
        let plugin = InstalledPlugin {
            name: "Heartbeat".into(),
            repo: None,
            path,
            models: vec!["ZV901".into()],
            capabilities: vec!["clock.advance".into()],
        };
        let mut sim = Simulator::default();
        sim.advance(1000, &[plugin]);
        assert!(
            sim.events
                .iter()
                .any(|event| event.message.contains("Heartbeat at 1000 ms"))
        );
    }
}
