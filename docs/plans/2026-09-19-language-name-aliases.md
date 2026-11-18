# Language-name aliases for `--exclude-ext`

## Problem

`--exclude-ext rust` silently does nothing today. The flag only matches raw file
extensions (`rs`, `py`, etc.), so users must know the exact extension, not the
language name.

## Goal

Allow `--exclude-ext rust` to exclude all `.rs` files, `--exclude-ext jsts` to
exclude all JS/TS files, etc. Language names should be case-insensitive. If a
value is already a valid extension, it passes through unchanged.

## Data Flow (today)

```
CLI args.exclude_ext: Vec<String>
  → src/cmd/analyze.rs:63  → cli_exclude_extensions
  → src/collector/ignore_file.rs:85  → should_include()
  → src/collector/exclude.rs:124  → is_excluded_by_cli()
  → raw ends_with(".{ext}") match
```

## Approach

**One new function + one call site.** No structural changes to the exclusion
pipeline.

### Step 1: Add `expand_language_aliases()` in `src/collector/exclude.rs`

```rust
/// Expand a language name to its file extensions.
/// Returns the input unchanged if it's already a raw extension.
/// Language names are case-insensitive.
pub fn expand_language_aliases(values: &[String]) -> Vec<String> {
    values
        .iter()
        .flat_map(|v| match v.to_lowercase().as_str() {
            "rust" => vec!["rs".into()],
            "jsts" | "js-ts" | "javascript" | "typescript" => {
                vec!["js".into(), "ts".into(), "jsx".into(), "tsx".into(), "mjs".into(), "cjs".into()]
            }
            "python" => vec!["py".into()],
            "go" | "golang" => vec!["go".into()],
            "java" => vec!["java".into()],
            "kotlin" => vec!["kt".into(), "kts".into()],
            "csharp" | "c#" => vec!["cs".into()],
            "php" => vec!["php".into()],
            "ruby" => vec!["rb".into()],
            "c" => vec!["c".into(), "h".into()],
            "cpp" | "c++" => vec!["cpp".into(), "hpp".into(), "h".into()],
            _ => vec![v.clone()], // pass through as-is (raw extension)
        })
        .collect()
}
```

The mapping derives from `detect_language()` in `fallback.rs:26-41` and
`SOURCE_EXTENSIONS` in `file_role.rs:25-28`, plus a few natural aliases
(`golang`, `c#`, `c++`, `javascript`, `typescript`).

### Step 2: Call it in `src/cmd/analyze.rs`

At line 63, create a local binding for the expanded extensions before the
`CollectOptions` struct:

```rust
let expanded_exts = expand_language_aliases(&args.exclude_ext);
// ...
cli_exclude_extensions: &expanded_exts,
```

### Step 3: Update CLI help text in `src/cli/analyze.rs`

Update the doc comment on `exclude_ext` (line 150-155):

```rust
/// Exclude files by extension or language name from analysis
///
/// Accepts bare extensions (no dot needed), compound extensions,
/// or language names (case-insensitive): rust, python, jsts, go,
/// java, kotlin, csharp, php, ruby, c.
/// Can be repeated: --exclude-ext jar --exclude-ext min.js --exclude-ext rust
```

### Step 4: Tests

In `src/collector/exclude.rs`:

- `expand_language_aliases_expands_known_names` — `"rust"` → `["rs"]`
- `expand_language_aliases_expands_aliases` — `"jsts"`, `"javascript"`,
  `"typescript"` → all produce `["js", "ts", "jsx", "tsx", "mjs", "cjs"]`
- `expand_language_aliases_case_insensitive` — `"Rust"`, `"RUST"` → `["rs"]`
- `expand_language_aliases_passes_through_raw_extensions` — `"jar"`, `"min.js"`
  → unchanged
- `expand_language_aliases_passes_through_unknown` — `"xyzzy"` → unchanged

## Files Changed

| File | Change |
|---|---|
| `src/collector/exclude.rs` | Add `expand_language_aliases()` + 5 unit tests |
| `src/cmd/analyze.rs` | Call `expand_language_aliases()` before passing to `CollectOptions` |
| `src/cli/analyze.rs` | Update doc comment on `exclude_ext` |

## Edge Cases

- **Case-insensitive**: `"Rust"`, `"PYTHON"`, `"C#"` all work
- **Raw extensions pass through**: `"jar"`, `"min.js"` still work as before
- **Unknown values pass through**: `"xyzzy"` is treated as a raw extension
  (harmless no-op)
- **Dot-prefixed inputs**: `".rs"` passes through as-is (already handled by
  `is_excluded_by_cli` which strips leading dots)
- **Cache invalidation**: expansion happens in `src/cmd/analyze.rs` *before*
  `resolve_snapshot()`, so the exclusion fingerprint hashes the *expanded*
  extensions. `"rust"` and `"rs"` (like `"C#"` and `"csharp"`) fingerprint
  identically and correctly share one cached snapshot; any genuinely new
  exclusion still invalidates stale snapshots

## Verification

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
```
