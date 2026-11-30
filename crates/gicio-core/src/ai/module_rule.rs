use super::modules::Module;

/// The planning rule that keeps each chunk inside one module of the project, naming the modules
/// the change touches when there are several.
pub fn module_rule(modules: &[Module]) -> String {
    let rule = "Never mix two modules of the project in one chunk. A module is a part the project builds or packages on its own (a package, library, sub-project, project of a solution…), usually with its own manifest or build file. A feature spanning several modules gets at least one chunk per module, modules others depend on first. This holds at every chunk size, even if it means more chunks; only a number of chunks the reviewer named may merge modules.";
    if modules.len() < 2 {
        return rule.into();
    }
    let names: Vec<String> = modules.iter().map(ToString::to_string).collect();
    format!("{rule} This change touches these modules (a file belongs to the deepest one above it): {}.", names.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::FilePath;

    #[test]
    fn names_the_modules_only_when_there_are_several() {
        let lib = Module::Dir(FilePath::new("libs/core").unwrap());
        assert!(!module_rule(std::slice::from_ref(&lib)).contains("touches"));
        assert!(module_rule(&[Module::RepoRoot, lib]).ends_with("touches these modules (a file belongs to the deepest one above it): the repository root, libs/core/."));
    }
}
