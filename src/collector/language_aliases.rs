/// Expand a language name to its file extensions.
///
/// Language names are case-insensitive; any other value passes through
/// trimmed and lowercased.
pub fn expand_language_aliases(values: &[String]) -> Vec<String> {
    values
        .iter()
        .flat_map(|v| {
            let normalized = v.trim().to_lowercase();
            match normalized.as_str() {
                "rust" => vec!["rs".into()],
                // `jsts` and `js-ts` cover both languages; `javascript` and
                // `typescript` name one language each.
                "jsts" | "js-ts" => {
                    vec![
                        "js".into(),
                        "ts".into(),
                        "jsx".into(),
                        "tsx".into(),
                        "mjs".into(),
                        "cjs".into(),
                        "mts".into(),
                        "cts".into(),
                    ]
                }
                "javascript" => vec!["js".into(), "jsx".into(), "mjs".into(), "cjs".into()],
                "typescript" => vec!["ts".into(), "tsx".into(), "mts".into(), "cts".into()],
                "python" => vec!["py".into(), "pyi".into()],
                "go" | "golang" => vec!["go".into()],
                "kotlin" => vec!["kt".into(), "kts".into()],
                "csharp" | "c#" => vec!["cs".into()],
                "ruby" => vec!["rb".into()],
                // C and C++ share `.h` headers, so both exclude them; `.c`
                // files are never C++ and `.cpp`/`.hpp` files are never C.
                "c" => vec!["c".into(), "h".into()],
                "cpp" | "c++" => vec![
                    "cpp".into(),
                    "cc".into(),
                    "cxx".into(),
                    "hpp".into(),
                    "hh".into(),
                    "hxx".into(),
                    "h".into(),
                ],
                // Raw extensions (and single-extension languages like `java`,
                // `php`, `swift` and `scala`, whose name is the extension) pass
                // through lowercased, matching `is_excluded_by_cli` and
                // keeping the exclusion fingerprint case-stable.
                _ => vec![normalized],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_language_aliases_maps_every_listed_name() {
        let expected: [(&str, &[&str]); 17] = [
            (
                "jsts",
                &["js", "ts", "jsx", "tsx", "mjs", "cjs", "mts", "cts"],
            ),
            (
                "js-ts",
                &["js", "ts", "jsx", "tsx", "mjs", "cjs", "mts", "cts"],
            ),
            ("javascript", &["js", "jsx", "mjs", "cjs"]),
            ("typescript", &["ts", "tsx", "mts", "cts"]),
            ("c", &["c", "h"]),
            ("cpp", &["cpp", "cc", "cxx", "hpp", "hh", "hxx", "h"]),
            ("python", &["py", "pyi"]),
            ("go", &["go"]),
            ("golang", &["go"]),
            ("java", &["java"]),
            ("kotlin", &["kt", "kts"]),
            ("csharp", &["cs"]),
            ("c#", &["cs"]),
            ("php", &["php"]),
            ("ruby", &["rb"]),
            ("rust", &["rs"]),
            ("c++", &["cpp", "cc", "cxx", "hpp", "hh", "hxx", "h"]),
        ];
        for (name, extensions) in expected {
            assert_eq!(
                expand_language_aliases(&[name.to_string()]),
                extensions.to_vec(),
                "language name '{name}'"
            );
        }
    }

    #[test]
    fn expand_language_aliases_expands_known_names() {
        let result = expand_language_aliases(&["rust".into()]);
        assert_eq!(result, vec!["rs"]);
    }

    #[test]
    fn expand_language_aliases_jsts_names_cover_both_languages() {
        for alias in &["jsts", "js-ts"] {
            let result = expand_language_aliases(&[alias.to_string()]);
            assert_eq!(
                result,
                vec!["js", "ts", "jsx", "tsx", "mjs", "cjs", "mts", "cts"],
                "alias '{alias}' should expand to JS/TS extensions"
            );
        }
    }

    #[test]
    fn expand_language_aliases_javascript_keeps_typescript() {
        assert_eq!(
            expand_language_aliases(&["javascript".into()]),
            vec!["js", "jsx", "mjs", "cjs"]
        );
    }

    #[test]
    fn expand_language_aliases_typescript_keeps_javascript() {
        assert_eq!(
            expand_language_aliases(&["typescript".into()]),
            vec!["ts", "tsx", "mts", "cts"]
        );
    }

    #[test]
    fn expand_language_aliases_case_insensitive() {
        for input in &["Rust", "RUST", "rust", "RuSt"] {
            let result = expand_language_aliases(&[input.to_string()]);
            assert_eq!(result, vec!["rs"], "input '{input}' should expand to rs");
        }
    }

    #[test]
    fn expand_language_aliases_passes_through_raw_extensions() {
        for ext in &["jar", "min.js", ".rs", "lock"] {
            let result = expand_language_aliases(&[ext.to_string()]);
            assert_eq!(
                result,
                vec![ext.to_string()],
                "raw extension '{ext}' should pass through"
            );
        }
    }

    #[test]
    fn expand_language_aliases_passes_through_unknown() {
        let result = expand_language_aliases(&["xyzzy".into()]);
        assert_eq!(result, vec!["xyzzy"]);
    }

    #[test]
    fn expand_language_aliases_splits_c_and_cpp() {
        // `.c` files are never C++ and `.cpp`/`.hpp` files are never C —
        // only the shared `.h` headers belong to both.
        assert_eq!(expand_language_aliases(&["c".into()]), vec!["c", "h"]);
        assert_eq!(
            expand_language_aliases(&["cpp".into()]),
            vec!["cpp", "cc", "cxx", "hpp", "hh", "hxx", "h"]
        );
        assert_eq!(
            expand_language_aliases(&["C++".into()]),
            vec!["cpp", "cc", "cxx", "hpp", "hh", "hxx", "h"]
        );
    }

    #[test]
    fn expand_language_aliases_python_covers_stub_files() {
        assert_eq!(
            expand_language_aliases(&["python".into()]),
            vec!["py", "pyi"]
        );
    }

    #[test]
    fn expand_language_aliases_dotted_c_and_cpp_stay_exact_extensions() {
        assert_eq!(
            expand_language_aliases(&[".c".into(), ".cpp".into(), ".c++".into()]),
            vec![".c", ".cpp", ".c++"]
        );
    }

    #[test]
    fn expand_language_aliases_trims_whitespace() {
        assert_eq!(expand_language_aliases(&[" rust ".into()]), vec!["rs"]);
        assert_eq!(expand_language_aliases(&[" jar ".into()]), vec!["jar"]);
    }

    #[test]
    fn expand_language_aliases_normalizes_fallback_case() {
        // Same behavior must mean same expansion: `is_excluded_by_cli`
        // matches case-insensitively, so `Swift` and `swift` must also share
        // an exclusion fingerprint.
        assert_eq!(
            expand_language_aliases(&["Swift".into()]),
            expand_language_aliases(&["swift".into()])
        );
        assert_eq!(expand_language_aliases(&["JAR".into()]), vec!["jar"]);
    }

    #[test]
    fn expand_language_aliases_pins_single_extension_languages() {
        // `swift` and `scala` have no mapping arm: the name already is the
        // extension, so they work by pass-through. Pin that, or a future
        // refactor of the match silently breaks them.
        for name in &["swift", "scala"] {
            assert_eq!(
                expand_language_aliases(&[name.to_string()]),
                vec![name.to_string()]
            );
        }
    }
}
