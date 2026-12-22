---
layout: center
---

## One command. Any repo.

```bash {1|2|3-8}
# No install, no config file, no setup
docker run --rm -v ./your-repo:/repo \
  lab.frogg.it:5050/edouard_mangel/barad-dur

━━━ Barad-dûr ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  Repository: your-repo on main
  Scope: 1,247 commits · 23 authors · 891 files
  Window: last 6 months
```

<div v-click class="mt-6 flex justify-center gap-8 text-center">
  <div class="p-4 rounded-lg bg-slate-800 min-w-24">
    <div class="text-3xl font-bold text-green-400">78</div>
    <div class="text-sm text-gray-400 mt-1">Overall</div>
  </div>
  <div class="p-4 rounded-lg bg-slate-800 min-w-24">
    <div class="text-3xl font-bold text-green-400">82</div>
    <div class="text-sm text-gray-400 mt-1">Health</div>
  </div>
  <div class="p-4 rounded-lg bg-slate-800 min-w-24">
    <div class="text-3xl font-bold text-amber-400">61</div>
    <div class="text-sm text-gray-400 mt-1">Coupling</div>
  </div>
  <div class="p-4 rounded-lg bg-slate-800 min-w-24">
    <div class="text-3xl font-bold text-green-400">85</div>
    <div class="text-sm text-gray-400 mt-1">Evolution</div>
  </div>
  <div class="p-4 rounded-lg bg-slate-800 min-w-24">
    <div class="text-3xl font-bold text-amber-400">67</div>
    <div class="text-sm text-gray-400 mt-1">Hygiene</div>
  </div>
  <div class="p-4 rounded-lg bg-slate-800 min-w-24">
    <div class="text-3xl font-bold text-green-400">74</div>
    <div class="text-sm text-gray-400 mt-1">Team</div>
  </div>
</div>

<!--
This is the entire install step. One Docker command. Mount your repo. Get a report.

The output is five categories, each scored 0 to 100. Green is good, amber is
a warning, red needs attention. You can see at a glance where to focus.

Let me show you what it actually looks like live.
-->

---
layout: center
class: text-center
---

# System Context

Who uses Barad-dûr and what does it talk to?

<!--
Before the live demo, let me place the tool in context.
This is a C4 context diagram — it shows Barad-dûr relative to the people
and systems around it.
-->

---

## C4 Context — Barad-dûr in its environment

```mermaid {scale: 0.48}
%%{init: {"c4": {"diagramMarginX": 10}}}%%
%% Mermaid wraps C4 rows at screen.availWidth: the narrow outer margin keeps three shapes per row at Slidev's export width.
C4Context
    title System Context — Barad-dûr Repository Analyzer

    Person(developer, "Developer", "Runs barad-dur locally or in CI/CD to assess repository health")
    Person(team, "Engineering Team", "Reviews HTML reports and dashboard in a browser")
    System_Ext(cicd, "CI/CD System", "GitLab CI / GitHub Actions pipeline that runs 'barad-dur gate' as a quality gate")

    System_Ext(gitrepo, "Git Repository", "Local or remote git repository — commits, blame, file tree, tags")
    System(baradur, "Barad-dûr", "CLI tool that analyzes git metadata and source code to produce scored health reports across 5 categories: Health, Coupling, Evolution, Git Hygiene, and Team")
    System_Ext(crates, "crates.io", "Rust package registry")

    System_Ext(npm, "npm Registry", "JavaScript package registry")
    System_Ext(osv, "OSV Database", "Open Source Vulnerability database")
    System_Ext(github, "GitHub API", "Optional enrichment for remote repos")

    Rel(developer, baradur, "analyze / gate / coupling / contributors", "CLI")
    Rel(team, baradur, "Views HTML report or React dashboard", "Browser")
    Rel(cicd, baradur, "Executes as a pipeline job", "CLI / exit code")
    Rel(baradur, gitrepo, "Reads commits, blame, file tree", "libgit2 / subprocess")
    Rel(baradur, crates, "Fetches package publish dates (cached 7d)", "HTTPS")
    Rel(baradur, npm, "Fetches package publish dates (cached 7d)", "HTTPS")
    Rel(baradur, osv, "Fetches CVE advisories (cached 7d)", "HTTPS")
    Rel(baradur, github, "Repo metadata when --token supplied", "HTTPS / REST")

    UpdateRelStyle(developer, baradur, $offsetX="-140")
    UpdateRelStyle(cicd, baradur, $offsetX="70")
    UpdateRelStyle(baradur, gitrepo, $offsetX="-160", $offsetY="55")
    UpdateRelStyle(baradur, crates, $offsetX="110", $offsetY="40")
    UpdateRelStyle(baradur, npm, $offsetX="-140")
    UpdateRelStyle(baradur, github, $offsetX="70")

    UpdateLayoutConfig($c4ShapeInRow="3", $c4BoundaryInRow="1")
```

<!--
Two types of users: the developer running it locally or in CI, and the
engineering team reviewing the HTML report or dashboard.

Externally it reads git history, optionally queries package registries for
dependency age, and the OSV database for CVEs. All external calls are cached
for 7 days so you don't hammer the APIs on every run.
-->

---
layout: center
class: text-center
---

<div class="text-6xl font-bold text-cyan-400">
LIVE DEMO
</div>

<div class="mt-4 text-xl text-gray-400">
<code>bash demo.sh</code>
</div>

<div class="mt-8 text-sm text-gray-500">
  ENTER → next step &nbsp;·&nbsp; s → skip &nbsp;·&nbsp; q → quit
</div>

<!--
Let's switch to the terminal. I'll run through 9 steps.
Each one shows a real command against a real repository.

Switch to terminal: bash docs/presentation/demo.sh
-->

---
layout: two-cols
---

## Demo recap — what we just saw

<div class="mt-4 space-y-3 text-sm">

<div v-click class="flex gap-3 items-start">
  <span class="text-cyan-400 font-mono mt-0.5">①</span>
  <div><strong>Zero-install Docker run</strong> — mount any repo, get a score immediately</div>
</div>

<div v-click class="flex gap-3 items-start">
  <span class="text-cyan-400 font-mono mt-0.5">②③</span>
  <div><strong>Time windows</strong> — <code>--since 3months</code> and <code>--all</code> to scope the analysis</div>
</div>

<div v-click class="flex gap-3 items-start">
  <span class="text-cyan-400 font-mono mt-0.5">④</span>
  <div><strong>Logical coupling</strong> — files that always change together, surfaced from git log</div>
</div>

<div v-click class="flex gap-3 items-start">
  <span class="text-cyan-400 font-mono mt-0.5">⑤</span>
  <div><strong>HTML report</strong> — self-contained file, opens offline, no server needed</div>
</div>

<div v-click class="flex gap-3 items-start">
  <span class="text-cyan-400 font-mono mt-0.5">⑥</span>
  <div><strong>JSON output</strong> — pipe into jq, store in a dashboard, build your own tooling</div>
</div>

<div v-click class="flex gap-3 items-start">
  <span class="text-cyan-400 font-mono mt-0.5">⑦</span>
  <div><strong>CI gate</strong> — <code>exit 1</code> below a threshold, wires into any pipeline</div>
</div>

</div>

::right::

<div class="ml-8 mt-8 space-y-4 text-sm">

<div v-click class="p-4 rounded-lg bg-slate-800">
<div class="text-xs text-gray-500 mb-2 font-mono">DOCKER ONE-LINER</div>

```bash
docker run --rm \
  -v ./repo:/repo \
  lab.frogg.it:5050/edouard_mangel/barad-dur
```
</div>

<div v-click class="p-4 rounded-lg bg-slate-800">
<div class="text-xs text-gray-500 mb-2 font-mono">CI GATE</div>

```yaml
quality-gate:
  script:
    - barad-dur gate . --min-score 70
```
</div>

<div v-click class="p-4 rounded-lg bg-slate-800">
<div class="text-xs text-gray-500 mb-2 font-mono">JSON FOR TOOLING</div>

```bash
barad-dur analyze . --json \
  | jq '.actions[:3][].title'
```
</div>

</div>

<!--
Quick summary of what we saw. The key point: everything you just saw was
the same binary, the same git history, different flags.

No agents, no LLM, no cloud service. Just deterministic, reproducible
analysis on your local machine.
-->

