//! Which CI jobs run on the self-hosted runner, and the switch that sends them
//! back to the shared runners.
//!
//! Heavy jobs ask for `$HEAVY_RUNNER_TAG`. The file defaults it to `local`, a
//! tag of the self-hosted runner, which also carries `local-protected` and
//! takes no untagged job. When that machine is down, a project CI/CD variable
//! `HEAVY_RUNNER_TAG=shared` overrides the default: every shared runner carries
//! `shared`. All other jobs stay untagged, on the shared runners.
//!
//! Read as text, like `field_test_ci_contract`: no YAML parser is among the
//! dependencies. The file is cut into its top-level sections (jobs, hidden
//! templates, `variables`, `default`), comment and blank lines dropped. Text
//! cannot see what YAML and GitLab resolve after parsing (repeated keys,
//! aliases and merge keys, `extends:`, `!reference`), so the tests pin a shape
//! of the file in which every tag GitLab applies is written where they look:
//!
//! - `workflow:` is pinned whole; its first rule sends merge request, trigger
//!   and schedule pipelines of unprotected refs to the shared runners: the
//!   self-hosted runner takes protected refs only (`ref_protected`), which
//!   GitLab enforces, not this file;
//! - top-level keys are unique, whatever anchor, tag or quotes they carry;
//! - the global `variables:` names `HEAVY_RUNNER_TAG` on one line,
//!   `  HEAVY_RUNNER_TAG: local`;
//! - each routed job opens with `{job}:`, a one-word `  stage:` and
//!   `  tags: [$HEAVY_RUNNER_TAG]`, so that nothing above that line can hold it
//!   inside a string, holds no other `tags` key and names the variable nowhere
//!   else;
//! - no other section holds a `tags` key (at any indentation, in block or flow
//!   style, quoted or not, behind an anchor or a tag), and none but the global
//!   `variables:` names the variable;
//! - no routed job, nor the global `variables:` or `workflow:`, holds an
//!   anchor, so no alias or merge key copies their `tags` or the variable;
//! - the file uses neither `extends:` nor `!reference` (either can copy a
//!   routed job's `tags`), nor `inherit:` (`inherit: variables:` without the
//!   variable leaves the literal `$HEAVY_RUNNER_TAG` as a job's tag, which no
//!   runner carries).
//!
//! Out of their reach: files added by `include:`, and keys in YAML's rarer
//! spellings (`? tags` on its own line, escaped characters such as `t\x61gs`).
//! Refused although GitLab would route them right, so the tests stay simple,
//! for example: a quoted default (`HEAVY_RUNNER_TAG: "local"`), the
//! `value:`/`description:` form, a quoted or block-style `tags` list, a merge
//! key or `tags` before a routed job's `stage:`, a trailing comment on the
//! default, a variable named `tags`, and `tags: []`. Each refusal fails with
//! the expected shape in its message. (`tags: [${HEAVY_RUNNER_TAG}]` is not
//! among them: unquoted in a flow list it is a YAML error.)

use std::collections::HashSet;

const CI: &str = include_str!("../.gitlab-ci.yml");

const TAG_VARIABLE: &str = "HEAVY_RUNNER_TAG";

/// The self-hosted runner's tag (runner 4182, `plagedouard-barad-dur`).
const SELF_HOSTED_TAG: &str = "local";

/// The jobs moved off the shared runners: both mutation sweeps, the four other
/// jobs that compile or test the whole crate, and the corpus sweep of
/// field-test (51 min on the shared runners against 8 min locally).
const ROUTED_JOBS: [&str; 7] = [
    "build",
    "test",
    "coverage",
    "semver-check",
    "mutation",
    "mutation-nightly",
    "field-test",
];

/// Sections that must stay on the shared runners and are the easiest to route
/// by accident: each shares a template, a `needs:` or a name with a routed job.
/// Named so the sweeps below cannot pass by finding no section at all.
const UNROUTED_NEIGHBOURS: [&str; 13] = [
    "default",
    ".rust-cache",
    ".rust-base",
    ".rust-base-merged",
    ".rust-tools-base",
    ".rust-tools-base-merged",
    "audit",
    "deny",
    "dashboard-contract",
    "self-analysis",
    "mutation-gate",
    "mutation-nightly-guard",
    "mutation-nightly-gate",
];

fn is_comment_or_blank(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.is_empty() || trimmed.starts_with('#')
}

/// A key at column 0. The comment above each job sits there too, and so may a
/// sequence item; neither starts a section.
fn starts_section(line: &str) -> bool {
    !line.starts_with([' ', '\t', '-']) && !is_comment_or_blank(line)
}

/// `text` from where a key would start: past the indentation, the sequence
/// dashes and the node properties YAML allows before a key, an anchor
/// (`&name`) and a tag (`!name`, `!!str`), in either order.
fn key_start(text: &str) -> &str {
    let mut rest = text.trim_start_matches([' ', '\t', '-']);
    while rest.starts_with(['&', '!']) {
        let end = rest.find([' ', '\t']).unwrap_or(rest.len());
        rest = rest[end..].trim_start();
    }
    rest
}

/// Every top-level section as (key, lines), header included, comments and
/// blank lines dropped: a comment never routes a job. The key is unquoted and
/// stripped of its anchor or tag: `"build":`, `&a build:`, `!!str build:` and
/// `build:` are the same key to YAML.
fn sections() -> Vec<(&'static str, Vec<&'static str>)> {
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
            let key = key_start(lines[start])
                .split(':')
                .next()
                .unwrap_or_default()
                .trim()
                .trim_matches(['"', '\'']);
            let body = lines[start..end]
                .iter()
                .copied()
                .filter(|line| !is_comment_or_blank(line))
                .collect();
            (key, body)
        })
        .collect()
}

fn section(key: &str) -> Vec<&'static str> {
    sections()
        .into_iter()
        .find(|(found, _)| *found == key)
        .map(|(_, lines)| lines)
        .unwrap_or_else(|| panic!("`{key}` is not a top-level section of .gitlab-ci.yml"))
}

/// Every section but the routed jobs, once each named neighbour is among them.
fn unrouted_sections() -> Vec<(&'static str, Vec<&'static str>)> {
    let all = sections();
    let unchecked: Vec<&str> = UNROUTED_NEIGHBOURS
        .into_iter()
        .filter(|name| all.iter().all(|(key, _)| key != name))
        .collect();
    assert!(
        unchecked.is_empty(),
        "sections not found, so not checked: {unchecked:?}"
    );
    all.into_iter()
        .filter(|(key, _)| !ROUTED_JOBS.contains(key))
        .collect()
}

fn mentions<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .copied()
        .filter(|line| line.contains(TAG_VARIABLE))
        .collect()
}

/// Whether `line` holds `name` as a mapping key, at any indentation: in block
/// style (`name:`, `- name:`), in flow style (`{name: x}`, `[name: x]`,
/// `, name: x`), quoted or not, behind an anchor or a tag (`&a name:`,
/// `!!str name:`), with or without blanks before the colon. The same text
/// inside a script counts too, which can only fail a check.
fn has_key(line: &str, name: &str) -> bool {
    let after_flow_indicators = line
        .match_indices(['{', '[', ','])
        .map(|(at, found)| at + found.len());
    std::iter::once(0)
        .chain(after_flow_indicators)
        .any(|start| {
            let candidate = key_start(&line[start..]);
            let quote = candidate.chars().next().filter(|c| matches!(c, '"' | '\''));
            let candidate = quote.map_or(candidate, |q| &candidate[q.len_utf8()..]);
            candidate
                .strip_prefix(name)
                .and_then(|rest| quote.map_or(Some(rest), |q| rest.strip_prefix(q)))
                .is_some_and(|rest| rest.trim_start().starts_with(':'))
        })
}

/// Whether `line` puts an anchor (`&name`) on a node: an `&` that opens a
/// value, a sequence item or a flow entry. A shell `&&` or `2>&1` does not.
fn has_anchor(line: &str) -> bool {
    line.match_indices('&').any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + 1..].chars().next();
        before.is_none_or(|c| c.is_whitespace() || matches!(c, '[' | '{' | ','))
            && after.is_some_and(|c| !c.is_whitespace() && c != '&')
    })
}

/// YAML keeps the last of two equal keys, while every test here reads the
/// first: a second `build:` or `variables:` would override what they checked.
#[test]
fn top_level_keys_are_unique() {
    let mut seen = HashSet::new();
    let repeated: Vec<&str> = sections()
        .into_iter()
        .map(|(key, _)| key)
        .filter(|key| !seen.insert(*key))
        .collect();
    assert!(
        repeated.is_empty(),
        "repeated top-level keys, of which YAML keeps only the last: {repeated:?}"
    );
}

#[test]
fn the_global_variables_name_the_heavy_runner_tag_once_set_to_local() {
    let expected = format!("  {TAG_VARIABLE}: {SELF_HOSTED_TAG}");
    let named: Vec<&str> = mentions(&section("variables"))
        .into_iter()
        .map(str::trim_end)
        .collect();

    assert_eq!(
        named,
        [expected.as_str()],
        "the global `variables:` must default {TAG_VARIABLE} to the self-hosted runner's tag, \
         on one line: YAML keeps the last of two keys"
    );
}

/// The self-hosted runner takes only protected refs (it is `ref_protected`): a
/// job of an unprotected pipeline asking for it stays pending until GitLab
/// drops it, after an hour with no runner able to take it. GitLab applies the
/// first workflow rule that matches, so the first one sends such a pipeline's
/// heavy jobs to the shared runners. Deleting it in a merge request strands
/// that request's heavy jobs; it cannot bring them to the self-hosted runner.
/// Pinned whole: YAML keeps the last of two equal keys, so a second `if:` or
/// `variables:` anywhere in that rule would silently undo it.
#[test]
fn unprotected_pipelines_send_the_heavy_jobs_to_the_shared_runners() {
    let expected = [
        "workflow:",
        "  rules:",
        r#"    - if: ($CI_MERGE_REQUEST_IID || $CI_PIPELINE_SOURCE == "trigger" || $CI_PIPELINE_SOURCE == "schedule") && $CI_COMMIT_REF_PROTECTED != "true""#,
        "      variables:",
        "        HEAVY_RUNNER_TAG: shared",
        "    - if: $CI_MERGE_REQUEST_IID",
        "    - if: $CI_COMMIT_BRANCH == $CI_DEFAULT_BRANCH",
        r"    - if: $CI_COMMIT_TAG =~ /^v\d+\.\d+\.\d+$/",
        r#"    - if: $CI_PIPELINE_SOURCE == "schedule""#,
        r#"    - if: $CI_PIPELINE_SOURCE == "trigger""#,
    ];
    assert_eq!(
        section("workflow"),
        expected,
        "`workflow:` must open with the rule that sends unprotected merge request, \
         trigger and schedule pipelines to the shared runners, and hold nothing else"
    );
}

/// The `tags` line is a key of the job only if nothing above it is still open:
/// a quoted scalar or a flow collection spanning lines takes a two-space
/// `  tags: [...]` line in as text, and the job ends up untagged.
#[test]
fn each_routed_job_opens_with_its_stage_then_its_tags() {
    let tags = format!("  tags: [${TAG_VARIABLE}]");
    for job in ROUTED_JOBS {
        let lines = section(job);
        let opening = lines.get(..3).unwrap_or(&lines[..]);
        let one_word_stage = opening
            .get(1)
            .and_then(|line| line.strip_prefix("  stage: "))
            .is_some_and(|stage| {
                !stage.is_empty() && stage.chars().all(|c| c.is_ascii_lowercase() || c == '-')
            });
        assert!(
            opening.len() == 3
                && opening[0] == format!("{job}:")
                && one_word_stage
                && opening[2] == tags,
            "`{job}` must open with `{job}:`, a one-word `  stage:` and `{tags}`, so that \
             no string or flow collection above can hold its `tags`: {opening:?}"
        );
    }
}

#[test]
fn each_routed_job_has_one_tags_key_asking_for_the_heavy_runner_tag_alone() {
    let expected = format!("  tags: [${TAG_VARIABLE}]");

    for job in ROUTED_JOBS {
        let lines = section(job);
        let tags_keys: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|line| has_key(line, "tags"))
            .map(str::trim_end)
            .collect();
        assert_eq!(
            tags_keys,
            [expected.as_str()],
            "`{job}` must hold one `tags` key, asking for {TAG_VARIABLE} alone: \
             YAML keeps the last of two"
        );
        assert!(
            lines[1..].iter().all(|line| line.starts_with("  ")),
            "`{job}` must indent its keys by two spaces, so that `{expected}` is one of them"
        );
        assert_eq!(
            mentions(&lines).len(),
            1,
            "`{job}` may name {TAG_VARIABLE} in its `tags:` only, never override it: {:?}",
            mentions(&lines)
        );
    }
}

/// A job gets a tag from a `tags` key: its own, `default:`'s, or one that an
/// alias, a merge key, `extends:` or `!reference` copies in. The two tests
/// after this one leave no copy of a routed job, so these keys are all there
/// is to look at.
#[test]
fn no_tags_key_outside_the_routed_jobs() {
    let found: Vec<(&str, &str)> = unrouted_sections()
        .into_iter()
        .flat_map(|(key, lines)| {
            lines
                .into_iter()
                .filter(|line| has_key(line, "tags"))
                .map(move |line| (key, line))
        })
        .collect();
    assert!(
        found.is_empty(),
        "only {ROUTED_JOBS:?} may hold a `tags` key; these would pin jobs to a runner \
         the {TAG_VARIABLE} switch does not steer (a variable named `tags` or a \
         `tags: []` counts too: rename or delete it): {found:?}"
    );
}

/// An alias, or a merge key `<<: *name`, copies the whole node its anchor
/// marks into a job whose text does not show it: a routed job's `tags`, or the
/// global `variables:`, whose `HEAVY_RUNNER_TAG: local` set on a job beats the
/// workflow rule's `shared`. Only these sections name the variable, so with no
/// anchor in them no alias can carry it.
#[test]
fn no_section_naming_the_heavy_runner_tag_holds_an_anchor() {
    let anchored: Vec<(&str, &str)> = ROUTED_JOBS
        .into_iter()
        .chain(["variables", "workflow"])
        .flat_map(|key| {
            section(key)
                .into_iter()
                .filter(|line| has_anchor(line))
                .map(move |line| (key, line))
        })
        .collect();
    assert!(
        anchored.is_empty(),
        "an alias of these would copy a routed job's `tags`, or {TAG_VARIABLE}, into \
         a job whose text does not show it: {anchored:?}"
    );
}

/// `extends:` and `!reference` name the job or template they copy from, and
/// GitLab resolves them after the YAML is parsed, so the text cannot follow
/// them to a routed job. `inherit: variables:` copies nothing but can cut a
/// job off from the global HEAVY_RUNNER_TAG. The file shares configuration
/// through anchors only.
#[test]
fn the_file_uses_neither_extends_reference_nor_inherit() {
    let found: Vec<&str> = sections()
        .into_iter()
        .flat_map(|(_, lines)| lines)
        .filter(|line| {
            has_key(line, "extends") || has_key(line, "inherit") || line.contains("!reference")
        })
        .collect();
    assert!(
        found.is_empty(),
        "`extends:` or `!reference` can copy a routed job's `tags` where these tests \
         do not look, and `inherit: variables:` can cut a job off from {TAG_VARIABLE}, \
         leaving the literal `${TAG_VARIABLE}` as its tag, which no runner carries; \
         extend this contract before using them: {found:?}"
    );
}

#[test]
fn only_the_routed_jobs_and_the_global_variables_name_the_heavy_runner_tag() {
    // `workflow:` is pinned whole by
    // unprotected_pipelines_send_the_heavy_jobs_to_the_shared_runners.
    let leaks: Vec<(&str, Vec<&str>)> = unrouted_sections()
        .into_iter()
        .filter(|(key, _)| *key != "variables" && *key != "workflow")
        .map(|(key, lines)| (key, mentions(&lines)))
        .filter(|(_, found)| !found.is_empty())
        .collect();
    assert!(
        leaks.is_empty(),
        "only {ROUTED_JOBS:?}, in their `tags:`, and the global `variables:` may name \
         {TAG_VARIABLE}; anywhere else it asks for the variable or overrides it, on a \
         template for every job that merges it: {leaks:?}"
    );
}
