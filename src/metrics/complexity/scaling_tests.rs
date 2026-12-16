//! Collection cost must grow roughly linearly with file size. Each test times the
//! same generated shape at `n` and `4 * n`: linear work scales about 4x (measured
//! up to 4.4x with parsing overhead), a quadratic pass 16x and a cubic one 64x.
//! The ratio uses the fastest of three runs per size, and each run is costed in
//! CPU time of the calling thread, not wall-clock time: on a saturated machine
//! (several mutation shards at once on one runner) the scheduler can park a
//! 30ms measurement for hundreds of milliseconds, which the wall clock counted
//! as work and turned into ratios above the limit (nightly 159010, shard 5:
//! ratio 13.4). `analyse_file` is single-threaded, so the thread's clock sees
//! all of its work.
use std::path::Path;
use std::time::Duration;

use cpu_time::ThreadTime;

const REPEATS: usize = 3;
const MAX_RATIO: f64 = 8.0;

fn cost_of(work: impl FnOnce()) -> Duration {
    let started = ThreadTime::now();
    work();
    started.elapsed()
}

fn fastest(path: &str, source: &str) -> Duration {
    (0..REPEATS)
        .map(|_| {
            cost_of(|| {
                std::hint::black_box(super::analyse_file(Path::new(path), source));
            })
        })
        .min()
        .unwrap()
}

#[test]
fn the_cost_ignores_time_spent_off_the_cpu() {
    let waited = cost_of(|| std::thread::sleep(Duration::from_millis(200)));
    assert!(
        waited < Duration::from_millis(50),
        "a 200ms sleep cost {waited:?}"
    );
}

#[test]
fn the_cost_counts_work_done_on_the_cpu() {
    let worked = cost_of(|| {
        let mut sum = 0u64;
        for i in 0..20_000_000u64 {
            sum = std::hint::black_box(sum.wrapping_add(i));
        }
        std::hint::black_box(sum);
    });
    assert!(
        worked > Duration::from_millis(1),
        "20M additions cost {worked:?}"
    );
}

fn assert_scales_linearly(path: &str, n: usize, generate: impl Fn(usize) -> String) {
    let small = fastest(path, &generate(n));
    let large = fastest(path, &generate(4 * n));
    let ratio = large.as_secs_f64() / small.as_secs_f64();
    assert!(
        ratio < MAX_RATIO,
        "{path}: n={n} took {small:?}, 4n took {large:?} (ratio {ratio:.1})"
    );
}

/// The shape of generated parsers (e.g. ANTLR's serialized ATN): one long
/// left-nested `+` chain of string literals.
fn concatenation(n: usize) -> String {
    vec!["\"ab\""; n].join(" + ")
}

#[test]
fn java_string_concatenation_scales_linearly() {
    assert_scales_linearly("src/Parser.java", 100, |n| {
        format!(
            "class Parser {{ static final String ATN = {}; }}\n",
            concatenation(n)
        )
    });
}

#[test]
fn csharp_string_concatenation_scales_linearly() {
    assert_scales_linearly("src/Parser.cs", 100, |n| {
        format!(
            "class Parser {{ const string Atn = {}; }}\n",
            concatenation(n)
        )
    });
}

#[test]
fn kotlin_string_concatenation_scales_linearly() {
    assert_scales_linearly("src/Parser.kt", 100, |n| {
        format!("object Parser {{ val atn = {} }}\n", concatenation(n))
    });
}

#[test]
fn javascript_call_chain_scales_linearly() {
    assert_scales_linearly("src/query.js", 100, |n| {
        format!("function build(x) {{ return x{}; }}\n", ".b()".repeat(n))
    });
}

#[test]
fn go_methods_on_one_type_scale_linearly() {
    assert_scales_linearly("src/api.go", 100, |n| {
        let methods: String = (0..n)
            .map(|i| format!("func (c *Client) Op{i}() int {{ return c.f }}\n"))
            .collect();
        format!("package api\ntype Client struct {{ f int }}\n{methods}")
    });
}

#[test]
fn python_module_expression_scales_linearly() {
    assert_scales_linearly("src/table.py", 800, |n| {
        format!("x = {}\n", vec!["1"; n].join(" + "))
    });
}
