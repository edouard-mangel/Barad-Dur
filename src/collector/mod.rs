#[cfg(test)]
mod assembly_parity_tests;
mod composer;
pub mod deps;
mod exclude;
pub mod gitcli;
mod ignore_file;
mod import_resolver;
mod language_aliases;
mod libgit;
mod progress;
mod snapshot_builder;
mod source_assembly;
#[cfg(test)]
pub(crate) mod testutil;
mod types;

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::snapshot::{
    Author, AuthorId, BlameLine, FileComplexity, FileEntry, RepoSnapshot, TimeWindow,
};

pub use exclude::{is_excluded_by_cli, is_excluded_by_defaults};
pub use ignore_file::exclude_fingerprint;
pub(crate) use ignore_file::BaradDurIgnore;
pub(crate) use import_resolver::{resolver_is_unreliable, resolves_imports};
pub use language_aliases::expand_language_aliases;
pub use progress::{NoProgress, Progress};
pub use types::CommitCollection;

/// Options steering a full snapshot collection. One value instead of a
/// procession of boolean flags (which this tool's own gate reports as
/// control coupling).
#[derive(Debug, Clone, Copy)]
pub struct SnapshotOptions<'a> {
    pub show_progress: bool,
    pub verbose: bool,
    pub skip_blame: bool,
    pub no_cache: bool,
    /// CLI `--exclude` globs — highest-precedence force-exclude layer.
    pub exclude_patterns: &'a [String],
    /// CLI `--exclude-ext` extensions — highest-precedence force-exclude layer.
    pub exclude_extensions: &'a [String],
    /// Whether the built-in default exclusions apply (lowest layer).
    pub use_default_excludes: bool,
}

impl Default for SnapshotOptions<'_> {
    fn default() -> Self {
        SnapshotOptions {
            show_progress: false,
            verbose: false,
            skip_blame: false,
            no_cache: false,
            exclude_patterns: &[],
            exclude_extensions: &[],
            use_default_excludes: true,
        }
    }
}

/// The repository's name as every reader reports it: the `origin` remote's
/// last URL segment when there is one (stable across worktrees and
/// checkout directories), else the work directory's basename.
pub(crate) fn repo_name_of(repo: &git2::Repository) -> String {
    if let Ok(remote) = repo.find_remote("origin") {
        if let Ok(url) = remote.url() {
            let segment = url.rsplit('/').next().unwrap_or(url);
            let segment = segment.rsplit(':').next().unwrap_or(segment);
            let name = segment.trim_end_matches(".git");
            if !name.is_empty() {
                return name.to_string();
            }
        }
    }
    repo.workdir()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string()
}

/// The checked-out branch's short name, `main` when HEAD is detached or
/// unborn; one definition for both readers.
pub(crate) fn default_branch_of(repo: &git2::Repository) -> String {
    repo.head()
        .ok()
        .and_then(|h| h.shorthand().ok().map(String::from))
        .unwrap_or_else(|| "main".to_string())
}

pub struct Collector {
    repo: git2::Repository,
    pub time_window: TimeWindow,
}

impl Collector {
    pub fn open(path: &Path, time_window: TimeWindow) -> Result<Self> {
        let repo = git2::Repository::discover(path).with_context(|| {
            format!(
                "'{}' is not a git repository. Run from a repo root or pass a path.",
                path.display()
            )
        })?;
        Ok(Collector { repo, time_window })
    }

    pub fn repo_name(&self) -> String {
        repo_name_of(&self.repo)
    }

    pub fn default_branch(&self) -> String {
        default_branch_of(&self.repo)
    }

    pub fn head_commit_hash(&self) -> Result<String> {
        let head = self.repo.head().context("Failed to get HEAD")?;
        let oid = head.target().context("HEAD has no target")?;
        Ok(oid.to_string())
    }

    /// Collect all commits in the time window, along with deduplicated authors.
    pub fn collect_commits(&self) -> Result<CommitCollection> {
        libgit::collect_commits(&self.repo, &self.time_window)
    }

    /// Collect the current file tree from HEAD.
    pub fn collect_files(&self) -> Result<Vec<FileEntry>> {
        libgit::collect_files(&self.repo)
    }

    /// Collect blame data for all non-binary files.
    pub fn collect_blame(
        &self,
        files: &[FileEntry],
        authors: &[Author],
        raw_email_to_id: &HashMap<String, AuthorId>,
        progress: &dyn Progress,
    ) -> Result<HashMap<PathBuf, Vec<BlameLine>>> {
        gitcli::collect_blame(self.repo_path(), files, authors, raw_email_to_id, progress)
    }

    /// Collect blame data, reusing cached entries for unchanged blobs.
    /// Returns (blame_map, updated_cache).
    pub fn collect_blame_cached(
        &self,
        files: &[FileEntry],
        authors: &[Author],
        raw_email_to_id: &HashMap<String, AuthorId>,
        cache: &crate::cache::blame::BlameCache,
        progress: &dyn Progress,
    ) -> Result<(
        HashMap<PathBuf, Vec<BlameLine>>,
        crate::cache::blame::BlameCache,
    )> {
        gitcli::collect_blame_cached(
            self.repo_path(),
            files,
            authors,
            raw_email_to_id,
            cache,
            progress,
        )
    }

    /// Check if this is a shallow clone.
    pub fn is_shallow(&self) -> bool {
        gitcli::is_shallow_clone(self.repo_path())
    }

    /// Analyse working-tree files for static complexity metrics.
    pub fn collect_file_metrics(&self, files: &[FileEntry]) -> HashMap<PathBuf, FileComplexity> {
        self.collect_file_metrics_with_progress(files, &NoProgress)
            .file_metrics
    }

    /// Build a complete RepoSnapshot with all data and derived indexes.
    pub fn collect_snapshot(&self) -> Result<RepoSnapshot> {
        self.collect_snapshot_with_progress(false)
    }

    /// Build a complete RepoSnapshot, optionally showing progress indicators.
    pub fn collect_snapshot_with_progress(&self, show_progress: bool) -> Result<RepoSnapshot> {
        self.collect_snapshot_inner(
            &self.head_commit_hash()?,
            &SnapshotOptions {
                show_progress,
                ..SnapshotOptions::default()
            },
        )
    }

    /// Build a complete RepoSnapshot with full control over display and phases.
    pub fn collect_snapshot_with_options(
        &self,
        opts: &SnapshotOptions<'_>,
    ) -> Result<RepoSnapshot> {
        // HEAD is observed here, once; every phase below reads from this SHA.
        self.collect_snapshot_inner(&self.head_commit_hash()?, opts)
    }

    pub fn repo_path(&self) -> &Path {
        self.repo.workdir().unwrap_or_else(|| self.repo.path())
    }
}
