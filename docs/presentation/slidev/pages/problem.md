---
layout: center
class: text-center
---

# You inherit a codebase.

<div v-click class="mt-6 text-2xl text-gray-300">
How do you know if it's healthy?
</div>

<div v-click class="mt-6 text-3xl font-bold text-amber-400">
You ask someone.
</div>

<div v-click class="mt-4 text-xl text-gray-400 italic">
And they give you a vibe.
</div>

<!--
We've all been there. New project, new codebase. You open a PR and someone
says "careful, that module is a mess." Or you discover a file that everyone
is afraid to touch. Or you find out the hard way that two unrelated files
always have to change together.

This knowledge lives in people's heads. And when those people leave, it
vanishes.
-->

---
layout: two-cols
---

## The hidden costs of "vibe-based" review

<div class="mt-4 space-y-4">

<div v-click>

**Bus factor**
One person owns 80% of the critical path.
Nobody knows until they're gone.

</div>

<div v-click>

**Logical coupling**
Two files always change together.
Nothing in the code reveals this.
Only git history does.

</div>

<div v-click>

**Dependency drift**
That library you pinned two years ago?
It has three CVEs now.

</div>

</div>

::right::

<div class="mt-16 ml-8 space-y-4">

<div v-click class="p-4 rounded-lg bg-red-900/30 border border-red-700/50 text-sm">
  <div class="font-bold text-red-400">Real incident</div>
  <div class="text-gray-300 mt-1">Mocked tests passed. Production migration failed. The mock didn't match the real DB schema.</div>
</div>

<div v-click class="p-4 rounded-lg bg-amber-900/30 border border-amber-700/50 text-sm">
  <div class="font-bold text-amber-400">Real incident</div>
  <div class="text-gray-300 mt-1">Senior engineer left. Nobody knew which 40 files they were the only author of. Six months of on-call pain followed.</div>
</div>

</div>

<!--
These aren't abstract problems. Every team I've talked to has a version of
these stories. The information exists — it's in the git history — but nobody
is reading it systematically.
-->

---
layout: center
class: text-center
---

# What if git history could answer these questions automatically?

<div v-click class="mt-8 text-5xl font-bold text-cyan-400">
It can.
</div>

<!--
Everything I just described — bus factor, coupling, drift — is computable
from git history and static analysis. The data is all there. Nobody was
reading it.

That's what Barad-dûr does.
-->

