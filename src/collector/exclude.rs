use std::path::Path;

/// Default file extensions excluded from analysis (translation/resource files).
/// These files change together by definition and inflate coupling/churn metrics.
const DEFAULT_EXCLUDE_EXTENSIONS: &[&str] = &[
    // Translation / resource files
    "resx", "po", "pot", "xlf", "xliff", "strings", "arb", "lproj",
    // Documentation files
    "md", "txt", "rst", "adoc", "textile",
];

/// Default compound extensions excluded from analysis (generated files).
/// These use suffix matching on the full filename (e.g. "pb.go" matches "user.pb.go").
const DEFAULT_EXCLUDE_COMPOUND_EXTENSIONS: &[&str] = &[
    // Protocol Buffers generated (compound extensions)
    "pb.go",
    "pb.h",
    "pb.cc",
    "pb.swift",
    // C# generated
    "g.cs",
    "generated.cs",
    // TypeScript declarations
    "d.ts",
    // Minified assets
    "min.js",
    "min.css",
];

/// Default path patterns excluded from analysis (tooling config, lockfiles).
/// Lockfiles inflate churn/coupling metrics without reflecting real code changes.
const DEFAULT_EXCLUDE_PATTERNS: &[&str] = &[
    // Lockfiles — use **/ prefix so nested paths (monorepos) are also excluded
    "**/pnpm-lock.yaml",
    "**/package-lock.json",
    "**/yarn.lock",
    "**/Cargo.lock",
    "**/Gemfile.lock",
    "**/poetry.lock",
    "**/composer.lock",
    "**/go.sum",
    "**/flake.lock",
    "**/*.lock",
    // App / environment config (churn noise, not real code changes)
    "**/appsettings*.json",
    "**/launchSettings.json",
    "**/.env*",
    // Generated Mock Service Worker browser bundles
    "**/mockServiceWorker.js",
    // Tooling directories
    ".claude/**",
    ".cursor/**",
    ".idea/**",
    ".vscode/**",
    // Barad-dur's own artifacts (don't measure our own config/cache)
    "**/.baraddurignore",
    ".repository-analysis/**",
    // ORM migrations / generated schemas (auto-generated, inflate churn)
    "**/Migrations/*.Designer.cs",
    "**/Migrations/*ModelSnapshot.cs",
    "**/migrations/*.py",
    "db/schema.rb",
    "prisma/migrations/**",
    "alembic/versions/**",
    // Internationalization / translation directories
    "**/i18n/**",
    "**/l10n/**",
    "**/locales/**",
    "**/locale/**",
    // Generated build artefact directories
    "**/node_modules/**",
    "**/vendor/**",
    "**/__pycache__/**",
    "**/*.egg-info/**",
    "**/target/**",
    "**/.next/**",
    "**/.nuxt/**",
    "**/out/**",
    "**/gen/**",
    "**/generated/**",
    "**/.gradle/**",
    "**/.mvn/**",
    "**/build/**",
    // Python protobuf generated (compound suffix, not a plain extension)
    "**/*_pb2.py",
];

/// True when the built-in default exclusions match `path` — by known
/// extension, compound extension (e.g. `min.js`, `_pb2.py`), or path glob.
pub fn is_excluded_by_defaults(path: &Path) -> bool {
    let path_str = path.to_string_lossy();
    let path_lower = path_str.to_lowercase();

    let by_extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|ext| ext.to_lowercase())
        .is_some_and(|ext| DEFAULT_EXCLUDE_EXTENSIONS.iter().any(|&e| e == ext));

    by_extension
        || DEFAULT_EXCLUDE_COMPOUND_EXTENSIONS
            .iter()
            .any(|&e| path_lower.ends_with(&format!(".{}", e)))
        || DEFAULT_EXCLUDE_PATTERNS
            .iter()
            .any(|p| glob_match::glob_match(p, &path_str))
}

/// True when the user-specified CLI layers match `path`: `--exclude` glob
/// patterns, or `--exclude-ext` extensions (simple and compound, e.g.
/// "jar", "min.js").
pub fn is_excluded_by_cli(path: &Path, patterns: &[String], extensions: &[String]) -> bool {
    let path_str = path.to_string_lossy();
    let path_lower = path_str.to_lowercase();

    extensions.iter().any(|ext| {
        let ext_lower = ext.trim_start_matches('.').to_lowercase();
        path_lower.ends_with(&format!(".{}", ext_lower))
    }) || patterns
        .iter()
        .any(|pattern| glob_match::glob_match(pattern, &path_str))
}

#[cfg(test)]
mod tests;
