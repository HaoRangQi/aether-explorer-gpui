use aether_plugin_sdk::v06::{Decision, Guest};

pub struct Filter;

impl Guest for Filter {
    fn activate() {}
    fn deactivate() {}

    fn enter(names: Vec<String>, mut input: Vec<bool>) -> Decision {
        for (name, keep) in names.iter().zip(&mut input) {
            *keep &= !name.starts_with('.')
                && !name.eq_ignore_ascii_case("Thumbs.db")
                && !name.eq_ignore_ascii_case("desktop.ini");
        }
        Decision::Finish(input)
    }

    fn leave(_: Vec<String>, _: Vec<bool>, output: Vec<bool>) -> Vec<bool> {
        output
    }
}

aether_plugin_sdk::export_remote_visibility_plugin!(Filter);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_hides_exact_metadata_names_and_respects_outer_mask() {
        let names = [
            ".env",
            "Thumbs.DB",
            "DESKTOP.ini",
            "desktop.ini.bak",
            "文档",
            "skip",
        ];
        let Decision::Finish(mask) = Filter::enter(
            names.map(str::to_owned).into(),
            vec![true, true, true, true, true, false],
        ) else {
            panic!("replacement must finish")
        };
        assert_eq!(mask, [false, false, false, true, true, false]);
    }
}
