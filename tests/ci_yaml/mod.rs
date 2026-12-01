//! `.gitlab-ci.yml` read as text, for the CI contract test of the CI image.
//!
//! The file is cut into its top-level sections (jobs, hidden templates,
//! `variables`, `stages`), comments and blank lines dropped, the way
//! `heavy_runner_routing_ci_contract` reads it. Templates merged with
//! `<<: *anchor` are followed, so a job is judged on what GitLab runs.
#![allow(dead_code)]

pub const CI: &str = include_str!("../../.gitlab-ci.yml");

/// The variables that name the image's tag and digest, in the global `variables:`.
pub const TAG_VARIABLE: &str = "CI_RUST_IMAGE_TAG";
pub const DIGEST_VARIABLE: &str = "CI_RUST_IMAGE_DIGEST";

/// What every job that runs a cargo tool pulls: the registry of the public
/// project `Edouard_Mangel/ci-images`, never this project's, by tag and by
/// digest, since froggit's registry cannot stop a tag from being pushed over.
pub const IMAGE: &str =
    "lab.frogg.it:5050/edouard_mangel/ci-images/ci-rust:$CI_RUST_IMAGE_TAG@$CI_RUST_IMAGE_DIGEST";

fn is_comment_or_blank(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.is_empty() || trimmed.starts_with('#')
}

fn starts_section(line: &str) -> bool {
    !line.starts_with([' ', '\t', '-']) && !is_comment_or_blank(line)
}

/// Every top-level section as (key, lines), header included.
pub fn sections() -> Vec<(&'static str, Vec<&'static str>)> {
    let lines: Vec<&'static str> = CI.lines().collect();
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| starts_section(line))
        .map(|(index, _)| index)
        .collect();
    let ends = starts.iter().skip(1).copied().chain([lines.len()]);

    starts
        .iter()
        .zip(ends)
        .map(|(&start, end)| {
            let key = lines[start].split(':').next().unwrap_or_default().trim();
            let body = lines[start..end]
                .iter()
                .copied()
                .filter(|line| !is_comment_or_blank(line))
                .collect();
            (key, body)
        })
        .collect()
}

pub fn section(key: &str) -> Vec<&'static str> {
    sections()
        .into_iter()
        .find(|(found, _)| *found == key)
        .map(|(_, lines)| lines)
        .unwrap_or_else(|| panic!("`{key}` is not a top-level section of .gitlab-ci.yml"))
}

/// Jobs GitLab runs: neither a hidden template nor a global keyword.
pub fn jobs() -> Vec<&'static str> {
    const KEYWORDS: [&str; 5] = ["workflow", "stages", "variables", "default", "include"];
    sections()
        .into_iter()
        .map(|(key, _)| key)
        .filter(|key| !key.starts_with('.') && !KEYWORDS.contains(key))
        .collect()
}

/// The sections a job merges with `<<: *anchor`, nearest first.
fn templates(lines: &[&str]) -> Vec<&'static str> {
    lines
        .iter()
        .filter_map(|line| line.strip_prefix("  <<: *"))
        .map(|anchor| {
            let marker = format!(": &{}", anchor.trim());
            sections()
                .into_iter()
                .find(|(_, lines)| lines[0].ends_with(&marker))
                .map(|(key, _)| key)
                .unwrap_or_else(|| panic!("no section defines the anchor `{}`", anchor.trim()))
        })
        .collect()
}

/// The lines of the global `default:`, which reach every job that does not set
/// the same key itself, or nothing when the file has none.
fn defaults() -> Vec<&'static str> {
    sections()
        .into_iter()
        .find(|(key, _)| *key == "default")
        .map(|(_, lines)| lines)
        .unwrap_or_default()
}

/// A job's lines, those of every template it merges, and those of `default:`.
/// Counting all of `default:` errs on the side of finding too much: a default
/// `before_script` the job overrides is still listed.
pub fn with_templates(job: &str) -> Vec<&'static str> {
    own_and_merged(job).into_iter().chain(defaults()).collect()
}

fn own_and_merged(job: &str) -> Vec<&'static str> {
    let own = section(job);
    let inherited: Vec<&'static str> = templates(&own)
        .into_iter()
        .flat_map(own_and_merged)
        .collect();
    own.into_iter().chain(inherited).collect()
}

/// A job-level key's inline value, from the job, else the first template that
/// sets it (a merge never overrides what the job states itself), else `default:`.
pub fn setting(job: &str, key: &str) -> Option<String> {
    merged_setting(job, key).or_else(|| inline(&defaults(), key))
}

fn merged_setting(job: &str, key: &str) -> Option<String> {
    let own = section(job);
    inline(&own, key).or_else(|| {
        templates(&own)
            .into_iter()
            .find_map(|template| merged_setting(template, key))
    })
}

fn inline(lines: &[&str], key: &str) -> Option<String> {
    let prefix = format!("  {key}:");
    lines
        .iter()
        .find_map(|line| line.strip_prefix(prefix.as_str()))
        .map(|value| value.trim().to_string())
}

/// A value of the global `variables:`, unquoted.
pub fn global_variable(name: &str) -> String {
    let prefix = format!("  {name}:");
    section("variables")
        .iter()
        .find_map(|line| line.strip_prefix(prefix.as_str()))
        .map(|value| value.trim().trim_matches(['"', '\'']).to_string())
        .unwrap_or_else(|| panic!("the global `variables:` must define {name}"))
}
