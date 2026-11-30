//! The models GitHub Copilot CLI accepts: `copilot help config` lists them under the `model`
//! setting. `auto` (Copilot picks the model) is accepted besides them.

use super::models::is_model_name;
use super::ModelName;

/// Arguments that print the settings, the accepted models among them.
pub const HELP_ARGS: &[&str] = &["help", "config"];

/// Lets Copilot pick the model; it then chooses the reasoning too.
pub const AUTO: &str = "auto";

/// Whether `model` is `auto`, which takes no reasoning effort.
pub fn is_auto(model: Option<&ModelName>) -> bool {
    model.is_some_and(|m| m.as_str().eq_ignore_ascii_case(AUTO))
}

/// The models listed under the `model` setting, `auto` first; `None` when the help lists none.
pub fn models_in_config_help(help: &str) -> Option<Vec<String>> {
    let mut lines = help.lines().skip_while(|l| !l.trim_start().starts_with("`model`:"));
    lines.next()?;
    let mut found = vec![AUTO.to_string()];
    for name in lines.map(str::trim).map_while(|l| l.strip_prefix("- ")) {
        let name = name.trim().trim_matches('"');
        if is_model_name(name) && !found.iter().any(|f| f == name) {
            found.push(name.to_string());
        }
    }
    (found.len() > 1).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELP: &str = "  `logLevel`: log level for CLI; defaults to \"default\".\n\n  `model`: AI model to use for Copilot CLI; can be changed with /model command or --model flag option.\n    - \"claude-sonnet-5.5\"\n    - \"gpt-6-luna\"\n    - \"claude-sonnet-5.5\"\n\n  `contextTier`: context window tier.\n    - Can also be set with --context flag\n";

    #[test]
    fn lists_the_models_of_the_model_setting_after_auto() {
        assert_eq!(models_in_config_help(HELP).unwrap(), ["auto", "claude-sonnet-5.5", "gpt-6-luna"]);
    }

    #[test]
    fn recognizes_auto() {
        assert!(is_auto(Some(&ModelName::new("auto").unwrap())));
        assert!(!is_auto(Some(&ModelName::new("gpt-6-luna").unwrap())));
        assert!(!is_auto(None));
    }

    #[test]
    fn help_without_models_is_none() {
        assert!(models_in_config_help("  `model`: AI model to use.\n\n  `other`: x\n").is_none());
        assert!(models_in_config_help("no settings here").is_none());
    }
}
