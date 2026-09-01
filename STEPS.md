# Steps

This repository is generated from the book *hello-playbook*. Do not open
pull requests here — change the book instead. Every row below is one
commit, and every tag is a permanent link to the code at that point.

| # | Tag | Expect | Subject | Source |
|---|---|---|---|---|
| 001 | `step-001-cargo-init` | pass | feat: a package that builds | [src/ch01-a-repo-that-builds.md](https://abstecker.github.io/hello-playbook/ch01-a-repo-that-builds.html#step-cargo-init) |
| 002 | `step-002-hello-runs` | pass | docs: cargo run prints the greeting | [src/ch01-a-repo-that-builds.md](https://abstecker.github.io/hello-playbook/ch01-a-repo-that-builds.html#step-hello-runs) |
| 003 | `step-003-makefile` | pass | build: one command runs everything | [src/ch02-the-gate.md](https://abstecker.github.io/hello-playbook/ch02-the-gate.html#step-makefile) |
| 004 | `step-004-make-help` | pass | build: make help lists the targets | [src/ch02-the-gate.md](https://abstecker.github.io/hello-playbook/ch02-the-gate.html#step-make-help) |
| 005 | `step-005-rustfmt` | pass | style: pin the formatter | [src/ch03-lints-and-format.md](https://abstecker.github.io/hello-playbook/ch03-lints-and-format.html#step-rustfmt) |
| 006 | `step-006-toolchain` | pass | build: pin the toolchain | [src/ch03-lints-and-format.md](https://abstecker.github.io/hello-playbook/ch03-lints-and-format.html#step-toolchain) |
| 007 | `step-007-lints` | pass | style: forbid unsafe, warn on pedantic | [src/ch03-lints-and-format.md](https://abstecker.github.io/hello-playbook/ch03-lints-and-format.html#step-lints) |
| 008 | `step-008-gate-fmt-clippy` | pass | build: fmt and clippy join the gate | [src/ch03-lints-and-format.md](https://abstecker.github.io/hello-playbook/ch03-lints-and-format.html#step-gate-fmt-clippy) |
| 009 | `step-009-greet-lib` | pass | feat: greet(), extracted into a library | [src/ch04-tests-and-failing-on-purpose.md](https://abstecker.github.io/hello-playbook/ch04-tests-and-failing-on-purpose.html#step-greet-lib) |
| 010 | `step-010-greet-test` | pass | test: greet uses the name it is given | [src/ch04-tests-and-failing-on-purpose.md](https://abstecker.github.io/hello-playbook/ch04-tests-and-failing-on-purpose.html#step-greet-test) |
| 011 | `step-011-test-that-fails` | test_fail | test: greet should ignore stray whitespace (failing) · exercise: Make the test pass | [src/ch04-tests-and-failing-on-purpose.md](https://abstecker.github.io/hello-playbook/ch04-tests-and-failing-on-purpose.html#step-test-that-fails) |
| 012 | `step-012-test-that-passes` | pass | fix: greet ignores stray whitespace · solves: `step-011-test-that-fails` | [src/ch04-tests-and-failing-on-purpose.md](https://abstecker.github.io/hello-playbook/ch04-tests-and-failing-on-purpose.html#step-test-that-passes) |
| 013 | `step-013-wont-compile` | compile_fail | feat: scratch module (does not compile) | [src/ch04-tests-and-failing-on-purpose.md](https://abstecker.github.io/hello-playbook/ch04-tests-and-failing-on-purpose.html#step-wont-compile) |
| 014 | `step-014-scratch-fixed` | pass | fix: parse the text instead of pretending it is a number | [src/ch04-tests-and-failing-on-purpose.md](https://abstecker.github.io/hello-playbook/ch04-tests-and-failing-on-purpose.html#step-scratch-fixed) |
| 015 | `step-015-deny-toml` | pass | chore: cargo-deny configuration | [src/ch05-supply-chain.md](https://abstecker.github.io/hello-playbook/ch05-supply-chain.html#step-deny-toml) |
| 016 | `step-016-security-scan` | pass | chore: one definition of the security scan | [src/ch05-supply-chain.md](https://abstecker.github.io/hello-playbook/ch05-supply-chain.html#step-security-scan) |
| 017 | `step-017-gate-test-audit` | pass | build: tests and the security scan join the gate | [src/ch05-supply-chain.md](https://abstecker.github.io/hello-playbook/ch05-supply-chain.html#step-gate-test-audit) |
| 018 | `step-018-tool-versions` | pass | chore: declare the toolchain for version managers | [src/ch06-ci.md](https://abstecker.github.io/hello-playbook/ch06-ci.html#step-tool-versions) |
| 019 | `step-019-ci-workflow` | pass | ci: run the gate on every push and pull request | [src/ch06-ci.md](https://abstecker.github.io/hello-playbook/ch06-ci.html#step-ci-workflow) |
| 020 | `step-020-drop-scratch` | pass | chore: remove the scratch module | [src/ch06-ci.md](https://abstecker.github.io/hello-playbook/ch06-ci.html#step-drop-scratch) |
| 021 | `step-021-shout` | test_fail | experiment: shout the greeting · on try/shout | [src/ch07-try-it-on-a-branch.md](https://abstecker.github.io/hello-playbook/ch07-try-it-on-a-branch.html#step-shout) |
| 022 | `step-022-greet-many` | pass | feat: greet_all(), one greeting per name · on feat/greet-many | [src/ch07-try-it-on-a-branch.md](https://abstecker.github.io/hello-playbook/ch07-try-it-on-a-branch.html#step-greet-many) |
| 023 | `step-023-greet-many-test` | pass | test: greet_all keeps the order · on feat/greet-many | [src/ch07-try-it-on-a-branch.md](https://abstecker.github.io/hello-playbook/ch07-try-it-on-a-branch.html#step-greet-many-test) |
| 024 | `step-024-changelog` | pass | docs: start a changelog | [src/ch07-try-it-on-a-branch.md](https://abstecker.github.io/hello-playbook/ch07-try-it-on-a-branch.html#step-changelog) |
| 025 | `step-025-merge-greet-many` | pass | merge: feat/greet-many · merges feat/greet-many | [src/ch07-try-it-on-a-branch.md](https://abstecker.github.io/hello-playbook/ch07-try-it-on-a-branch.html#step-merge-greet-many) |
| 026 | `step-026-session` | pass | feat: a Session that answers one line at a time | [src/ch08-talk-to-it.md](https://abstecker.github.io/hello-playbook/ch08-talk-to-it.html#step-session) |
| 027 | `step-027-repl-example` | pass | feat: a terminal shell over Session | [src/ch08-talk-to-it.md](https://abstecker.github.io/hello-playbook/ch08-talk-to-it.html#step-repl-example) |
| 028 | `step-028-repl-wasm` | pass | feat: the same Session, compiled to wasm | [src/ch08-talk-to-it.md](https://abstecker.github.io/hello-playbook/ch08-talk-to-it.html#step-repl-wasm) |
| 029 | `step-029-long-names` | pass | feat: refuse a name longer than forty characters | [src/ch09-when-it-breaks.md](https://abstecker.github.io/hello-playbook/ch09-when-it-breaks.html#step-long-names) |
| 030 | `step-030-long-names-reply` | pass | fix: answer a long name instead of panicking | [src/ch09-when-it-breaks.md](https://abstecker.github.io/hello-playbook/ch09-when-it-breaks.html#step-long-names-reply) |
| 031 | `step-031-yell` | test_fail | test: yell should raise the voice (failing) · exercise: Make yell raise its voice | [src/ch09-when-it-breaks.md](https://abstecker.github.io/hello-playbook/ch09-when-it-breaks.html#step-yell) |
| 032 | `step-032-yell-done` | pass | fix: yell raises the voice · solves: `step-031-yell` | [src/ch09-when-it-breaks.md](https://abstecker.github.io/hello-playbook/ch09-when-it-breaks.html#step-yell-done) |

## Follow along

`bower-follow` walks this repository one step at a time, on a branch of
your own, and runs the same checks that verified the book:

```sh
cargo install --git https://github.com/ImperialBower/bower bower-follow
bower-follow start --from test-that-fails  # a branch `follow` at that step
bower-follow where  # the step, its chapter, its link
bower-follow check  # the book's own verification, on your tree
bower-follow next   # the next step's diff and files
bower-follow next --hands-on  # only its tests and build files: you write the rest
```

On an exercise, `check` judges your answer and `next` accepts a tree
that passes. In a fork's CI, `bower-follow check --at <step>` judges a
step with no `start`. Nothing here leaves your machine.
