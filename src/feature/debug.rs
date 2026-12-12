//! Running one section script on its own, so its returned structure can be
//! inspected without opening the app.

use crate::feature::script;
use crate::feature::script::error::ScriptError;
use crate::feature::script::shell::ShellRunner;
use std::path::Path;
use std::sync::Arc;

/// Runs the script at `path` exactly as the app would and returns the
/// section it produced as pretty-printed JSON. Nothing is cached or written
/// to the output directory.
pub fn inspect(path: &Path, runner: Arc<dyn ShellRunner>) -> Result<String, ScriptError> {
    let section = script::run_file(path, runner)?;
    serde_json::to_string_pretty(&section).map_err(|error| ScriptError::Schema(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::script::shell::fake::FakeShell;
    use std::fs;
    use tempfile::TempDir;

    fn script_file(source: &str) -> (TempDir, std::path::PathBuf) {
        let dir = TempDir::new().expect("temp dir");
        let path = dir.path().join("section.js");
        fs::write(&path, source).expect("write script");
        (dir, path)
    }

    fn fake() -> Arc<FakeShell> {
        Arc::new(FakeShell::outputting("hello"))
    }

    #[test]
    fn prints_the_section_the_script_returns() {
        let (_dir, path) = script_file("({ title: \"Mine\", items: [] });");

        let json = inspect(&path, fake()).expect("should run");

        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        assert_eq!(value["title"], "Mine");
        assert_eq!(value["items"], serde_json::json!([]));
    }

    #[test]
    fn scripts_can_call_shell() {
        let (_dir, path) = script_file("({ title: shell(\"echo hi\").trim(), items: [] });");

        let json = inspect(&path, fake()).expect("should run");

        assert!(json.contains("hello"));
    }

    #[test]
    fn a_missing_file_is_a_read_error() {
        let error = inspect(Path::new("/definitely/not/a/file.js"), fake()).expect_err("fails");

        assert!(matches!(error, ScriptError::Read(_)));
    }

    #[test]
    fn a_throwing_script_is_an_evaluate_error() {
        let (_dir, path) = script_file("throw new Error(\"boom\");");

        let error = inspect(&path, fake()).expect_err("fails");

        assert!(matches!(&error, ScriptError::Evaluate(message) if message.contains("boom")));
    }

    #[test]
    fn a_script_without_a_final_object_is_not_an_object() {
        let (_dir, path) = script_file("const x = 1;");

        let error = inspect(&path, fake()).expect_err("fails");

        assert_eq!(error, ScriptError::NotAnObject);
    }

    #[test]
    fn a_wrongly_shaped_object_is_a_schema_error() {
        let (_dir, path) = script_file("({ title: 1 });");

        let error = inspect(&path, fake()).expect_err("fails");

        assert!(matches!(error, ScriptError::Schema(_)));
    }
}
