---
theme: default
title: "Barad-dûr — The All-Seeing Repository Analyzer"
titleTemplate: "%s"
info: |
  Barad-dûr is a CLI tool that turns git history into scored, actionable
  health reports across five categories: Health, Coupling, Evolution,
  Hygiene, and Team.
author: Edouard Mangel
keywords: rust, git, code-quality, metrics, devtools
highlighter: shiki
lineNumbers: true
transition: slide-left
mdc: true
colorSchema: dark
fonts:
  sans: "Inter"
  mono: "Fira Code"
---

# Barad-dûr

**The All-Seeing Repository Analyzer**

<div class="mt-8 text-gray-400 text-xl">
One command. A score. A list of what to fix next.
</div>

<div class="abs-br m-8 flex gap-2 text-sm text-gray-500">
  <span>github.com/edouard-mangel/Barad-Dur</span>
</div>

<!--
Welcome. Today I'm going to show you a tool I built to answer a question that
I think every engineer has had at some point: is this codebase healthy?

Not "does it compile" — we have CI for that. I mean: is it well-structured,
well-maintained, sustainable? The kind of question you usually answer with
a gut feeling after spending a few weeks in the code.

What if you could measure that in one command?
-->

---
src: ./pages/problem.md
---

---
src: ./pages/demo.md
---

---
src: ./pages/how-it-works.md
---

---
src: ./pages/closing.md
---
