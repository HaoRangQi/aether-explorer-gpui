use aether_plugin_sdk::v07::{Candidate, Guest, SelectedName};

pub struct Prefix;

impl Guest for Prefix {
    fn propose(handler: String, files: Vec<SelectedName>) -> Result<Vec<Candidate>, String> {
        if handler != "prefix" {
            return Err("Unknown rename command".into());
        }
        let mut changes = Vec::new();
        for file in files {
            if file.display_name.starts_with("sorted-") {
                continue;
            }
            let new_name = format!("sorted-{}", file.display_name);
            if new_name.len() > 255 {
                return Err("Name too long after adding prefix".into());
            }
            changes.push(Candidate {
                token: file.token,
                new_name,
            });
        }
        if changes.is_empty() {
            return Err("All selected names already start with sorted-".into());
        }
        Ok(changes)
    }
}

aether_plugin_sdk::export_rename_plugin!(Prefix);

#[cfg(test)]
mod tests {
    use super::*;
    fn file(name: &str) -> SelectedName {
        SelectedName {
            token: "opaque".into(),
            display_name: name.into(),
        }
    }
    #[test]
    fn keeps_token_and_full_name_skipping_existing_prefix() {
        let names =
            Prefix::propose("prefix".into(), vec![file("sorted-a"), file("归档.tar.gz")]).unwrap();
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].token, "opaque");
        assert_eq!(names[0].new_name, "sorted-归档.tar.gz");
    }
    #[test]
    fn rejects_empty_oversized_or_unknown_requests() {
        for name in ["sorted-x", &"长".repeat(83)] {
            assert!(Prefix::propose("prefix".into(), vec![file(name)]).is_err());
        }
        assert!(Prefix::propose("other".into(), vec![file("x")]).is_err());
    }
}
