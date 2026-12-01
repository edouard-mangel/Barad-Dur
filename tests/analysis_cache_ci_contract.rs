//! Only main writes the self-analysis cache whose history main publishes.
//!
//! `self-analysis` keeps `.repository-analysis/` (blame cache and `trends.json`,
//! which gains a point on every `analyze` run and feeds the trend charts on
//! Pages) in the cache key `barad-dur-analysis-main`. With `ci_separated_caches`,
//! protected and unprotected pipelines use separate copies, and since GitLab
//! 18.4.5 a pipeline started by a Maintainer or Owner uses the `-protected`
//! copy whatever its branch: every merge request pipeline the owner starts
//! shares main's copy. Saving it there mixes merge-result points into main's
//! history, and a branch bumping the history schema replaces main's history
//! before the merge (the archived `.bak` is not cached, so main loses it). So
//! the job reads the cache everywhere and saves it on main only.
//!
//! Read as text, like `heavy_runner_routing_ci_contract`.

const CI: &str = include_str!("../.gitlab-ci.yml");

/// The lines of the top-level section `key`, from its header to the next
/// top-level key, comments and blank lines dropped.
fn section(key: &str) -> Vec<&'static str> {
    let header = format!("{key}:");
    let mut lines = CI.lines().skip_while(|line| *line != header);
    let first = lines
        .next()
        .unwrap_or_else(|| panic!("`{key}` is not a top-level section of .gitlab-ci.yml"));
    std::iter::once(first)
        .chain(lines.take_while(|line| line.starts_with([' ', '\t', '-', '#']) || line.is_empty()))
        .filter(|line| {
            let trimmed = line.trim_start();
            !trimmed.is_empty() && !trimmed.starts_with('#')
        })
        .collect()
}

#[test]
fn only_main_saves_the_self_analysis_cache() {
    let job = section("self-analysis");
    let rules = [
        "  rules:",
        "    - if: $CI_COMMIT_BRANCH == $CI_DEFAULT_BRANCH",
        "      variables:",
        "        ANALYSIS_CACHE_POLICY: pull-push",
        "    - when: on_success",
        "      variables:",
        "        ANALYSIS_CACHE_POLICY: pull",
    ];
    let at = job
        .iter()
        .position(|line| *line == rules[0])
        .expect("self-analysis must hold `rules:` choosing its cache policy");
    assert_eq!(
        job.get(at..at + rules.len()).unwrap_or(&job[at..]),
        &rules[..],
        "main saves the analysis cache (pull-push); every other pipeline only reads it (pull)"
    );

    let cache = [
        "    - key: barad-dur-analysis-main",
        "      policy: $ANALYSIS_CACHE_POLICY",
    ];
    let at = job
        .iter()
        .position(|line| *line == cache[0])
        .expect("self-analysis must keep the `barad-dur-analysis-main` cache");
    assert_eq!(
        job.get(at..at + cache.len()).unwrap_or(&job[at..]),
        &cache[..],
        "the `barad-dur-analysis-main` cache must take its policy from ANALYSIS_CACHE_POLICY"
    );
}

/// YAML keeps the last of two equal keys, and an unset policy means
/// pull-push: a second `rules:` without the variable, or a second `policy:`
/// on the entry, would undo the pins above while they still match.
#[test]
fn the_cache_policy_keys_appear_once() {
    let job = section("self-analysis");
    let count = |wanted: &str| {
        job.iter()
            .filter(|line| line.trim_start().starts_with(wanted))
            .count()
    };
    assert_eq!(
        count("rules:"),
        1,
        "self-analysis must hold exactly one `rules:`"
    );
    let policies: Vec<&str> = job
        .iter()
        .copied()
        .filter(|line| line.trim_start().starts_with("policy:"))
        .collect();
    assert_eq!(
        policies,
        vec!["      policy: pull", "      policy: $ANALYSIS_CACHE_POLICY"],
        "one policy per cache entry: rust-registry pulls, barad-dur-analysis-main follows the rules"
    );
    let settings: Vec<&str> = job
        .iter()
        .copied()
        .filter(|line| line.contains("ANALYSIS_CACHE_POLICY:"))
        .collect();
    assert_eq!(
        settings,
        vec![
            "        ANALYSIS_CACHE_POLICY: pull-push",
            "        ANALYSIS_CACHE_POLICY: pull"
        ],
        "only the two rules may set ANALYSIS_CACHE_POLICY"
    );
}

#[test]
fn no_other_job_touches_the_analysis_cache() {
    let uses = CI
        .lines()
        .filter(|line| line.contains("barad-dur-analysis"))
        .count();
    assert_eq!(
        uses, 1,
        "only self-analysis may name the `barad-dur-analysis-main` cache key"
    );
}
