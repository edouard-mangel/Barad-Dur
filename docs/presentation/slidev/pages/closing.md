---
layout: two-cols
---

## What's next

<div class="mt-4 space-y-4 text-sm">

<div v-click class="p-3 rounded-lg bg-slate-800 border-l-4 border-cyan-500">
  <div class="font-bold text-cyan-400">Afferent / efferent coupling metrics</div>
  <div class="text-gray-300 mt-1">Fan-in and fan-out per module. Identifies God modules and overly abstract utilities.</div>
</div>

<div v-click class="p-3 rounded-lg bg-slate-800 border-l-4 border-purple-500">
  <div class="font-bold text-purple-400">Instability index</div>
  <div class="text-gray-300 mt-1">Robert Martin's I = Ce / (Ca + Ce). Quantifies how much a module resists change.</div>
</div>

<div v-click class="p-3 rounded-lg bg-slate-800 border-l-4 border-green-500">
  <div class="font-bold text-green-400">Watch mode</div>
  <div class="text-gray-300 mt-1">Post-commit hook that prints a delta summary after each commit. Instant feedback loop.</div>
</div>

<div v-click class="p-3 rounded-lg bg-slate-800 border-l-4 border-amber-500">
  <div class="font-bold text-amber-400">Multi-repo coupling</div>
  <div class="text-gray-300 mt-1">Detect temporal coupling across repo boundaries in a monorepo workspace.</div>
</div>

</div>

::right::

<div class="ml-8 mt-8 space-y-4 text-sm">

<div v-click>

**Mutation testing in CI**
Every push runs mutation tests scoped to changed files.
Kill rate ≥ 80% required to merge.

```yaml
mutation-gate:
  script:
    - cargo mutants --in-place
      --timeout 60
      --jobs 4
```

</div>

<div v-click>

**Dogfooding score**

We run Barad-dûr on itself on every push.

<div class="mt-2 flex gap-3">
  <div class="p-2 rounded bg-slate-700 text-center flex-1">
    <div class="text-xl font-bold text-green-400">83</div>
    <div class="text-xs text-gray-400">today</div>
  </div>
  <div class="p-2 rounded bg-slate-700 text-center flex-1">
    <div class="text-xl font-bold text-green-400">↑ +4</div>
    <div class="text-xs text-gray-400">this month</div>
  </div>
</div>

</div>

</div>

<!--
Three things I find genuinely interesting about what's coming:

Afferent/efferent coupling is the metric that tells you which modules
are "load-bearing" vs "disposable". It's the difference between a module
that many things depend on vs one that depends on many things.

The instability index from Robert Martin's package design principles.
A module with high instability is fine if it's a leaf. If it's a shared
dependency with high instability, you have a problem.

And watch mode — imagine seeing a score delta after every commit.
"Your coupling score dropped 3 points. Here's why." That's the feedback
loop I want.
-->

---
layout: center
class: text-center
---

# Try it now

<div class="mt-6 text-left inline-block">

```bash
docker run --rm -v ./your-repo:/repo \
  lab.frogg.it:5050/edouard_mangel/barad-dur
```

</div>

<div class="mt-8 flex gap-12 justify-center text-sm text-gray-400">
  <div>
    <div class="text-white font-bold">Source</div>
    <div>github.com/edouard-mangel/Barad-Dur</div>
  </div>
  <div>
    <div class="text-white font-bold">Registry</div>
    <div>lab.frogg.it:5050/edouard_mangel/barad-dur</div>
  </div>
  <div>
    <div class="text-white font-bold">Issues / PRs</div>
    <div>GitHub mirror — open, welcome</div>
  </div>
</div>

<div class="mt-12 text-3xl">
  🙋 Questions?
</div>

<!--
That's the whole talk. One command, five categories, a score from 0 to 100,
and a list of what to fix next.

If you run it tonight on your own repo and the coupling score is alarming,
that's a feature, not a bug.

I'm happy to take questions.
-->

---
layout: center
class: text-center
---

## Appendix — Scoring weights

| Category | Weight | What it measures |
|---|---|---|
| **Health** | 25% | Bus factor, binary files, file sizes, shallow clone |
| **Evolution** | 25% | Commit frequency, file ages, churn velocity |
| **Hygiene** | 20% | WIP commits, fixup rate, merge commit ratio |
| **Coupling** | 20% | Co-change pairs, import cycles, component depth |
| **Team** | 10% | Author distribution, ownership concentration |

<div class="mt-4 text-sm text-gray-400">
Weights are configurable per-repo via <code>.repository-analysis/barad-dur.toml</code>
</div>

<!--
Backup slide for the Q&A. The weights are opinionated defaults — every team
can tune them. A security-focused team might weight Deps more heavily.
A legacy-codebase team might care more about Evolution.
-->

---
layout: center
class: text-center
---

## Appendix — Score bands

<div class="mt-6 flex gap-6 justify-center">
  <div class="p-6 rounded-xl bg-green-900/40 border border-green-700/50 min-w-36">
    <div class="text-4xl font-bold text-green-400">71–100</div>
    <div class="text-green-300 mt-2 font-semibold">Good</div>
    <div class="text-sm text-gray-400 mt-1">Healthy, maintainable</div>
  </div>
  <div class="p-6 rounded-xl bg-amber-900/40 border border-amber-700/50 min-w-36">
    <div class="text-4xl font-bold text-amber-400">41–70</div>
    <div class="text-amber-300 mt-2 font-semibold">Warning</div>
    <div class="text-sm text-gray-400 mt-1">Technical debt accumulating</div>
  </div>
  <div class="p-6 rounded-xl bg-red-900/40 border border-red-700/50 min-w-36">
    <div class="text-4xl font-bold text-red-400">0–40</div>
    <div class="text-red-300 mt-2 font-semibold">Critical</div>
    <div class="text-sm text-gray-400 mt-1">Needs immediate attention</div>
  </div>
</div>

<div class="mt-8 text-sm text-gray-400">
Band thresholds are serialised into every report and read by the dashboard.<br/>
They are never hardcoded in the renderer.
</div>

<!--
The band thresholds live in src/scoring.rs and are serialised into every
report. The renderer reads them from the report — it never hardcodes 71 or 41.
This means you can tune them and the HTML report will reflect your thresholds
automatically.
-->
