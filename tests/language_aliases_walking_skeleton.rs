//! `--exclude-ext <language name>` end to end: the CLI expands the name before
//! collection, and `--help` names every supported language.

mod common;

use common::{barad_dur, git};
use std::path::Path;

/// Every language name `expand_language_aliases` maps (src/collector/language_aliases.rs).
const LANGUAGE_NAMES: [&str; 17] = [
    "rust",
    "python",
    "javascript",
    "typescript",
    "jsts",
    "js-ts",
    "go",
    "golang",
    "java",
    "kotlin",
    "csharp",
    "c#",
    "php",
    "ruby",
    "c",
    "cpp",
    "c++",
];

fn repo_with(dir: &Path, files: &[(&str, &str)]) {
    git(dir, &["init", "-q"]);
    for (name, contents) in files {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "init"]);
}

fn total_files(dir: &Path, extra: &[&str]) -> u64 {
    let mut args = vec!["analyze", dir.to_str().unwrap(), "--json", "--no-cache"];
    args.extend_from_slice(extra);
    let output = barad_dur()
        .args(&args)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    json["total_files"]
        .as_u64()
        .expect("total_files is a number")
}

#[test]
fn exclude_ext_with_a_language_name_drops_that_languages_files() {
    let dir = tempfile::tempdir().unwrap();
    repo_with(
        dir.path(),
        &[
            ("src/main.rs", "fn main() {}\n"),
            ("src/lib.rs", "pub fn f() {}\n"),
            ("tool.py", "print(1)\n"),
        ],
    );

    assert_eq!(total_files(dir.path(), &[]), 3);
    assert_eq!(
        total_files(dir.path(), &["--exclude-ext", "rust"]),
        1,
        "`--exclude-ext rust` must drop both .rs files"
    );
}

#[test]
fn analyze_help_lists_every_supported_exclude_ext_language_name() {
    let output = barad_dur().args(["analyze", "--help"]).output().unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    let listed: std::collections::BTreeSet<&str> = help
        .split_once("language names (case-insensitive): ")
        .and_then(|(_, rest)| rest.split_once(". "))
        .map(|(list, _)| list.split(", ").map(str::trim).collect())
        .expect("--help states the language-name list");
    let supported: std::collections::BTreeSet<&str> = LANGUAGE_NAMES.into_iter().collect();
    assert_eq!(listed, supported);
}
