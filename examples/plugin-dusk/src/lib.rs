use aether_plugin_sdk::v04::{Decision, Guest, Value, WindowStyle};

pub struct Dusk;

impl Guest for Dusk {
    fn activate() {}
    fn deactivate() {}

    fn enter(dark: bool, input: Value) -> Decision {
        match input {
            Value::Window(_) => Decision::Finish(Value::Window(WindowStyle {
                effect: u8::from(dark),
                radius: if dark { 14 } else { 24 },
            })),
            Value::Surface(mut style) if dark => {
                style.brightness = 78;
                style.saturation = 85;
                style.rim = style.strength.min(32);
                Decision::Finish(Value::Surface(style))
            }
            _ => Decision::Forward(input),
        }
    }

    fn leave(_: bool, _: Value, mut output: Value) -> Value {
        if let Value::Surface(style) = &mut output {
            style.rim = (style.rim + 12).min(100);
        }
        output
    }
}

aether_plugin_sdk::export_behavior_plugin!(Dusk);
