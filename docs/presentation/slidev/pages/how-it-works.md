---
layout: center
class: text-center
---

# How does it work?

<div class="mt-4 text-gray-400">
For the engineers in the room
</div>

<!--
Now let's lift the hood. I'll keep this brief — the architecture is
deliberately simple, and that simplicity is the point.
-->

---

## C4 Container — internal components

```mermaid {scale: 0.55}
C4Container
    title Container Diagram — Barad-dûr Internal Components

    Person(developer, "Developer / CI Pipeline")

    System_Boundary(baradur, "Barad-dûr (Rust binary)") {
        Container(cli, "CLI Layer", "Rust / clap", "Parses subcommands: analyze, gate, backfill, coupling, watch, contributors. Dispatches to cmd/ handlers.")
        Container(collector, "Collector", "Rust / git2 + rayon", "Reads git commits and file tree via libgit2. Runs parallel git blame (rayon). Computes tree-sitter AST complexity for 8 languages.")
        Container(cache, "Snapshot Cache", "bincode on disk", "Serializes RepoSnapshot to snapshot.bin. Invalidated on HEAD change or time-window change. Separate blame cache keyed by blob OID.")
        Container(snapshot, "RepoSnapshot", "Rust struct", "Shared data model: commits, authors, files, blame map, complexity, import graph, co-change pairs. Indexes built once on construction.")
        Container(metrics, "Metrics Engine", "Rust — pure functions", "Five category modules: Health, Team, Evolution, Hygiene, Coupling + optional Deps. Each is a pure function (snapshot) → CategoryResult 0–100.")
        Container(scorer, "Scorer", "Rust", "Aggregates CategoryResults: weighted overall score, top actions, hotspot files, coupling pairs, author ownership, import cycles.")
        Container(renderer, "Renderer", "Rust", "Three output modes: CLI (colored table), JSON (serde_json), HTML (embedded JS/CSS, self-contained).")
        Container(registry, "Registry Client", "Rust / ureq", "Queries crates.io, npm, PyPI, NuGet for package dates. OSV for CVEs. Cached 7 days.")
    }

    Container(dashboard, "React Dashboard", "React 19 + Vite + Tailwind 4", "Browser drag-and-drop report viewer.")

    Rel(developer, cli, "Invokes subcommand", "CLI")
    Rel(cli, collector, "Opens repo, triggers collection")
    Rel(collector, cache, "Reads/writes snapshot.bin")
    Rel(collector, snapshot, "Builds RepoSnapshot")
    Rel(cache, snapshot, "Returns cached snapshot on hit")
    Rel(snapshot, metrics, "Passed as read-only input")
    Rel(metrics, scorer, "Vec<CategoryResult>")
    Rel(scorer, renderer, "AnalysisReport")
    Rel(renderer, developer, "stdout / file / browser")
    Rel(cli, registry, "When --deps flag set")
    Rel(renderer, dashboard, "Exports report.json")

    UpdateLayoutConfig($c4ShapeInRow="4", $c4BoundaryInRow="1")
```

<!--
Single Rust binary. The logical boundaries are modules, not services —
no microservices, no network hops, no daemon.

The key insight: RepoSnapshot is built once and passed as a read-only
value to all metric functions. Each category module is a pure function
that takes the snapshot and returns a score. Easy to test, easy to add new metrics.
-->

---

## Data pipeline

```mermaid {scale: 0.58}
flowchart LR
    subgraph Sources["Git Repository"]
        G1[git log]
        G2[git blame\nparallel]
        G3[file tree]
        G4[lock files]
        G5[source AST]
    end

    subgraph Cache["Cache (.repository-analysis/)"]
        C1[(snapshot.bin)]
        C2[(blame cache\nblob OID)]
        C3[(deps-cache\n7-day TTL)]
    end

    subgraph Collect["Collector"]
        COL[libgit.rs\ngitcli.rs\nsnapshot_builder.rs]
    end

    subgraph Snap["RepoSnapshot"]
        SN["commits · authors\nfiles · blame\ncomplexity · imports\nco-change pairs"]
    end

    subgraph Metrics["Metrics Engine — pure functions"]
        M1[Health]
        M2[Team]
        M3[Evolution]
        M4[Hygiene]
        M5[Coupling]
        M6[Deps]
    end

    subgraph Reg["Registries"]
        R1[crates.io\nnpm · PyPI]
        R2[OSV CVEs]
    end

    subgraph Score["Scorer"]
        SC["AnalysisReport\nweighted score\nactions · hotspots"]
    end

    subgraph Out["Outputs"]
        O1[CLI]
        O2[JSON]
        O3[HTML]
    end

    G1 & G2 & G3 & G5 --> COL
    G4 --> R1 & R2
    C1 -- hit --> SN
    C2 --> COL
    COL --> SN --> C1
    SN --> M1 & M2 & M3 & M4 & M5
    R1 & R2 --> M6
    R1 <--> C3
    M1 & M2 & M3 & M4 & M5 & M6 --> SC
    SC --> O1 & O2 & O3

    style Sources fill:#1e3a5f,stroke:#3b82f6
    style Cache fill:#3d2e00,stroke:#ca8a04
    style Collect fill:#14532d,stroke:#16a34a
    style Snap fill:#1a3a1a,stroke:#22c55e
    style Metrics fill:#2e1065,stroke:#7c3aed
    style Reg fill:#500724,stroke:#db2777
    style Score fill:#431407,stroke:#ea580c
    style Out fill:#1e293b,stroke:#475569
```

<!--
This is the full data pipeline left to right. The key properties:
- Everything to the right of the snapshot is pure computation — no I/O
- The cache short-circuits the expensive collection phase on repeated runs
- The five metric modules run independently and could be parallelized
- Deps is the only optional path — requires --deps flag and a lock file
-->

---

## Sequence — `barad-dur analyze .`

```mermaid {scale: 0.52}
sequenceDiagram
    autonumber
    actor Dev as Developer
    participant CLI as CLI
    participant Cache as Snapshot Cache
    participant Collector as Collector
    participant Metrics as Metrics Engine
    participant Scorer as Scorer
    participant Renderer as Renderer

    Dev->>CLI: barad-dur analyze .
    CLI->>Cache: load snapshot.bin — is HEAD + window stale?

    alt Cache hit
        Cache-->>CLI: RepoSnapshot (from bincode)
    else Cache miss
        CLI->>Collector: open(path, time_window)
        Collector->>Collector: git2::Repository::discover
        Collector->>Collector: collect_commits() via libgit2
        Collector->>Collector: collect_files() — HEAD tree
        Collector->>Collector: parallel git blame (rayon)
        Note over Collector: blob-OID cache skips unchanged files
        Collector->>Collector: tree-sitter AST complexity (8 langs)
        Collector-->>CLI: RepoSnapshot + save to cache
    end

    CLI->>Metrics: compute_health(snapshot)
    CLI->>Metrics: compute_team(snapshot)
    CLI->>Metrics: compute_evolution(snapshot)
    CLI->>Metrics: compute_hygiene(snapshot)
    CLI->>Metrics: compute_coupling(snapshot)
    Metrics-->>CLI: Vec<CategoryResult>

    CLI->>Scorer: build_report(snapshot, categories, weights)
    Note over Scorer: Health 25% · Evolution 25%<br/>Hygiene 20% · Coupling 20% · Team 10%
    Scorer-->>CLI: AnalysisReport

    CLI->>Renderer: render(report, format)
    Renderer-->>Dev: CLI table / JSON / HTML
```

<!--
The sequence makes the cache benefit obvious: steps 3–9 (collection)
are skipped on a cache hit. For a large repo, blame is the expensive
step — rayon parallelizes it across files, and the blob-OID cache skips
files whose content hasn't changed between runs.

The five metric functions at the bottom are pure and independent — they
just take the snapshot struct and return a score.
-->

---
layout: two-cols
---

## Design principles

<div class="mt-4 space-y-6">

<div v-click>

### Pure functions all the way down

```rust
// Every metric module follows this contract
fn compute_health(snapshot: &RepoSnapshot) -> CategoryResult {
    // no I/O, no mutation, deterministic
}
```

Same snapshot = same result, always. Easy to test.

</div>

<div v-click>

### Cache invalidation you can reason about

The snapshot cache is stale when:
- HEAD commit changes, **or**
- The requested time window changes

```rust
pub fn is_stale(cached: &RepoSnapshot,
                current_head: &str,
                requested: &TimeWindow) -> bool
```

</div>

</div>

::right::

<div class="ml-8 mt-4 space-y-6">

<div v-click>

### Adding a metric takes 3 steps

1. Pure function in `src/metrics/<module>.rs`
2. Register in `src/scorer.rs` → `build_report()`
3. Unit tests via `src/metrics/testutil.rs`

No framework. No magic. Just a function.

</div>

<div v-click>

### Security enforced at the pipeline level

```
cargo deny   → blocks known CVEs on every push
cargo audit  → advisory database check
semgrep      → static taint analysis
```

The `deny` job failed this morning — two `git2` advisories.
Fixed, merged, shipped in the same session. 🔧

</div>

</div>

<!--
The functional paradigm was a deliberate choice. Pure functions are trivial
to test, trivial to reason about, and trivial to parallelise.

The cache invalidation bug we fixed today — the --since flag being ignored —
is a perfect example of why the time window has to be part of the cache key,
not just the HEAD commit hash.

The security pipeline caught it, the fix was two lines of Rust.
-->

