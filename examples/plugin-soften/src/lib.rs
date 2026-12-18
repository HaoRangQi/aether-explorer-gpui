use aether_plugin_sdk::v04::{Decision, Guest, Value};

pub struct Soften;

impl Guest for Soften {
    fn activate() {}
    fn deactivate() {}

    fn enter(_: bool, mut input: Value) -> Decision {
        if let Value::Surface(style) = &mut input {
            style.strength /= 2;
        }
        Decision::Forward(input)
    }

    fn leave(_: bool, _: Value, mut output: Value) -> Value {
        match &mut output {
            Value::Window(style) if style.effect != 2 => style.radius = (style.radius + 8).min(64),
            Value::Surface(style) => style.rim /= 2,
            _ => {}
        }
        output
    }
}

aether_plugin_sdk::export_behavior_plugin!(Soften);
