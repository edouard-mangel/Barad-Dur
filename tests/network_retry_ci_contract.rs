//! Network failures on the runners must not fail a pipeline at the first try.
//!
//! Three nightlies were lost to them on the same commit that passed on other
//! nights: on 2026-12-13 and 2026-12-14 `build-presentation` died while
//! Playwright downloaded its browser during `pnpm install` (ECONNRESET), and on
//! 2026-12-15 `fmt-check` died fetching the sources (HTTP 502 from froggit).
//! A failed download is a `script_failure`, which the `default:` retry leaves
//! out on purpose, so the download is retried inside the job, by
//! `scripts/ci-retry.sh`; the source fetch is retried by the runner.
#![cfg(unix)]

mod ci_yaml;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const RETRY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/ci-retry.sh");

/// An empty directory of the test's own, where its command counts its runs.
fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ci-retry-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `ci-retry.sh <attempts> 0 sh -c <command>` in `dir`.
fn retry(dir: &Path, attempts: &str, command: &str) -> Output {
    Command::new("sh")
        .args([RETRY, attempts, "0", "sh", "-c", command])
        .current_dir(dir)
        .output()
        .unwrap()
}

fn runs(dir: &Path) -> usize {
    fs::read_to_string(dir.join("runs")).map_or(0, |text| text.lines().count())
}

#[test]
fn a_command_that_succeeds_runs_once() {
    let dir = scratch("once");

    let output = retry(&dir, "3", "echo run >> runs");

    assert!(output.status.success());
    assert_eq!(runs(&dir), 1);
}

#[test]
fn a_command_that_fails_twice_passes_on_its_third_attempt() {
    let dir = scratch("third");

    let output = retry(&dir, "3", "echo run >> runs; [ \"$(wc -l < runs)\" -ge 3 ]");

    assert!(output.status.success(), "{output:?}");
    assert_eq!(runs(&dir), 3);
}

#[test]
fn a_command_that_keeps_failing_stops_after_the_given_attempts_with_its_status() {
    let dir = scratch("gives-up");

    let output = retry(&dir, "3", "echo run >> runs; exit 7");

    assert_eq!(output.status.code(), Some(7));
    assert_eq!(runs(&dir), 3);
}

#[test]
fn the_number_of_attempts_is_the_one_asked_for() {
    let dir = scratch("two");

    let output = retry(&dir, "2", "echo run >> runs; exit 7");

    assert_eq!(output.status.code(), Some(7));
    assert_eq!(runs(&dir), 2);
}

#[test]
fn each_failed_attempt_is_reported_in_the_job_log() {
    let dir = scratch("reported");

    let output = retry(&dir, "2", "exit 7");

    let log = String::from_utf8_lossy(&output.stderr);
    assert!(log.contains("attempt 1 of 2 failed (exit 7)"), "{log}");
    assert!(log.contains("giving up"), "{log}");
}

#[test]
fn an_argument_with_a_space_reaches_the_command_as_one_argument() {
    let dir = scratch("argument");

    let status = Command::new("sh")
        .args([
            RETRY,
            "1",
            "0",
            "sh",
            "-c",
            "printf %s \"$1\" > seen",
            "_",
            "a b",
        ])
        .current_dir(&dir)
        .status()
        .unwrap();

    assert!(status.success());
    assert_eq!(fs::read_to_string(dir.join("seen")).unwrap(), "a b");
}

#[test]
fn the_presentation_build_retries_its_install() {
    let job = ci_yaml::section("build-presentation");

    assert!(
        job.iter().any(|line| line.trim()
            == "- sh \"$CI_PROJECT_DIR/scripts/ci-retry.sh\" 3 20 pnpm install --frozen-lockfile"),
        "the install downloads a browser and must go through ci-retry.sh: {job:#?}"
    );
    assert!(
        !job.iter()
            .any(|line| line.trim().starts_with("- pnpm install")),
        "no install may run outside ci-retry.sh: {job:#?}"
    );
}

#[test]
fn the_runner_retries_a_failed_source_fetch() {
    assert_eq!(ci_yaml::global_variable("GET_SOURCES_ATTEMPTS"), "3");
}
