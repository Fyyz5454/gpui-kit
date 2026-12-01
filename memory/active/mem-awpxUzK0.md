---
id: mem-awpxUzK0
title: "gh CLI fork-aware: fork+upstream kurulumunda gh pr list upstream'e bakar, fork için -R şart"
tags:
  - github
  - gh-cli
  - fork
  - gotcha
author: Fyyz5454
source: memory_propose
proposed_at: 2026-12-01T06:08:01.674Z
---
When a repo has origin = user's fork and upstream = original repo (fork setup), gh CLI's default repo resolution picks the UPSTREAM repo. So `gh pr list --author @me` returns empty even when your fork has open PRs. Always query your fork explicitly: `gh pr list -R <user>/<repo> --author @me`. Verify with `git remote -v` first. Real example: gpui-kit work — fork had 7 open PRs, plain `gh pr list` returned nothing, leading to a false "PRs not opened yet" conclusion.
