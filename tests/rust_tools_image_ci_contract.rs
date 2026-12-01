//! The CI image of the jobs that run a cargo tool.
//!
//! test, coverage, audit, deny, semver-check and both mutation sweeps used to
//! download cargo-binstall from GitHub's `latest` release (unpinned, no
//! checksum), then their tool, at the start of every job. Once the heavy jobs
//! moved to the self-hosted runner they all left from one IP, and on pipeline
//! 153634 a burst of shards got 403s and GitHub's 60-requests-an-hour limit.
//!
//! They now run in the pinned `ci-rust` image of `Edouard_Mangel/ci-images`,
//! pulled at the tag `CI_RUST_IMAGE_TAG`. It lives there, not here, because only
//! the owner pushes to that public project, while this project's registry is
//! writable by its Developers and by the job token of any of its pipelines, so
//! nothing in this file may build or push it. Its Dockerfile, tag script and
//! publishing jobs are tested in ci-images (tests/test-ci-rust-image.sh).

mod ci_yaml;

use ci_yaml::{
    global_variable, jobs, sections, setting, with_templates, DIGEST_VARIABLE, IMAGE, TAG_VARIABLE,
};

/// Every job that runs a cargo tool, so every job that must run in the image.
const TOOL_JOBS: [&str; 7] = [
    "test",
    "coverage",
    "audit",
    "deny",
    "semver-check",
    "mutation",
    "mutation-nightly",
];

/// What a job runs to fetch a tool, a toolchain or a component, or the host it
/// fetched them from. `rustup` covers `component add`, `toolchain` and
/// `target`, all baked into the image, and `cargo +` a toolchain override.
const DOWNLOADS: [&str; 9] = [
    "apt-get",
    "apk add",
    "curl",
    "wget",
    "binstall",
    "cargo install",
    "rustup",
    "cargo +",
    "github.com",
];

/// Jobs still allowed to name github.com, and why. `github-sync` pushes this
/// repository to its GitHub mirror and fetches nothing. `docker` downloads
/// cosign on main and tag pipelines only, on the shared runners: left for a
/// change of its own. Pinned as a set, so the list can only shrink knowingly.
const GITHUB_EXEMPT: [&str; 2] = ["docker", "github-sync"];

/// What building or pushing the CI image from this project would need.
const IMAGE_BUILDERS: [&str; 3] = ["kaniko", "Dockerfile.ci", "$CI_REGISTRY_IMAGE/ci-rust"];

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Shape only: which tag and digest ci-images published is read from its main
/// pipeline, not from this repository.
#[test]
fn the_image_is_named_by_a_12_hex_tag_and_a_sha256_digest() {
    let tag = global_variable(TAG_VARIABLE);
    assert!(
        is_lower_hex(&tag, 12),
        "{TAG_VARIABLE} must be the 12 hex digits ci-images' scripts/ci-rust-tag.sh \
         prints for the image its main pipeline published, not {tag:?}"
    );
    let digest = global_variable(DIGEST_VARIABLE);
    assert!(
        digest
            .strip_prefix("sha256:")
            .is_some_and(|hex| is_lower_hex(hex, 64)),
        "{DIGEST_VARIABLE} must be the sha256:<64 hex> digest ci-images pushed under that \
         tag, so a later push over the tag cannot change what runs here, not {digest:?}"
    );
}

#[test]
fn no_job_names_its_own_image_tag_or_digest() {
    let overrides: Vec<(&str, &str)> = sections()
        .into_iter()
        .filter(|(key, _)| *key != "variables")
        .flat_map(|(key, lines)| lines.into_iter().map(move |line| (key, line)))
        .filter(|(_, line)| {
            let line = line.trim_start();
            line.starts_with(&format!("{TAG_VARIABLE}:"))
                || line.starts_with(&format!("{DIGEST_VARIABLE}:"))
        })
        .collect();
    assert!(
        overrides.is_empty(),
        "the image is chosen once, in the global variables: {overrides:?}"
    );
}

#[test]
fn every_tool_job_pulls_the_image_from_ci_images_and_only_they_do() {
    for job in TOOL_JOBS {
        assert_eq!(
            setting(job, "image").as_deref(),
            Some(IMAGE),
            "`{job}` runs a cargo tool, so it must run in ci-images' ci-rust image"
        );
    }

    let mut on_image: Vec<&str> = jobs()
        .into_iter()
        .filter(|job| setting(job, "image").as_deref() == Some(IMAGE))
        .collect();
    on_image.sort_unstable();
    let mut expected = TOOL_JOBS.to_vec();
    expected.sort_unstable();
    assert_eq!(
        on_image, expected,
        "the jobs on the CI image are the tool jobs"
    );
}

#[test]
fn no_job_of_this_project_builds_or_pushes_the_ci_image() {
    let builders: Vec<(&str, &str)> = sections()
        .into_iter()
        .flat_map(|(key, lines)| lines.into_iter().map(move |line| (key, line)))
        .filter(|(_, line)| IMAGE_BUILDERS.iter().any(|builder| line.contains(builder)))
        .collect();
    assert!(
        builders.is_empty(),
        "the ci-rust image is published by ci-images only: {builders:?}"
    );

    let mentions: Vec<(&str, &str)> = sections()
        .into_iter()
        .flat_map(|(key, lines)| lines.into_iter().map(move |line| (key, line)))
        .filter(|(_, line)| line.contains("ci-rust"))
        .filter(|(_, line)| line.trim() != format!("image: {IMAGE}"))
        .collect();
    assert!(
        mentions.is_empty(),
        "ci-rust is only ever pulled here: {mentions:?}"
    );

    let dockerfile = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Dockerfile.ci");
    assert!(
        !dockerfile.exists(),
        "the image's Dockerfile lives in ci-images (images/ci-rust)"
    );
}

#[test]
fn no_tool_job_installs_anything_when_it_runs() {
    for job in TOOL_JOBS {
        let found: Vec<&str> = with_templates(job)
            .into_iter()
            .filter(|line| DOWNLOADS.iter().any(|download| line.contains(download)))
            .collect();
        assert!(
            found.is_empty(),
            "`{job}` (with its templates) still fetches at run time: {found:?}"
        );
    }
}

#[test]
fn no_job_reaches_github_but_the_exempt_ones_and_none_installs_a_cargo_tool() {
    let mut on_github: Vec<&str> = sections()
        .into_iter()
        .filter(|(_, lines)| lines.iter().any(|line| line.contains("github.com")))
        .map(|(key, _)| key)
        .collect();
    on_github.sort_unstable();
    assert_eq!(
        on_github, GITHUB_EXEMPT,
        "no job script may name GitHub but these: tools come from the CI image"
    );

    let installs: Vec<(&str, &str)> = sections()
        .into_iter()
        .flat_map(|(key, lines)| lines.into_iter().map(move |line| (key, line)))
        .filter(|(_, line)| line.contains("binstall") || line.contains("cargo install"))
        .collect();
    assert!(
        installs.is_empty(),
        "cargo tools come from the CI image, never from a job: {installs:?}"
    );
}
