# AGENTS.md — SigmaOS-mkdir

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.
- Fidelity target: byte-identical observable behaviour vs the reference
  tool where applicable.

## Component notes

- mkdir(1)-compatible directory operation
- Faithful port of GNU coreutils mkdir.c + lib/modechange.c
  (mode_compile/mode_adjust: octal + [ugoa][+-=][rwxXstugo] symbolic
  modes, COPY_EXISTING/X_IF_ANY_X flags) + lib/mkdir-p.c +
  lib/mkancesdirs.c + lib/dirchownmod.c semantics: -p ancestor
  creation with umask_ancestor, -m via mode_adjust + post-create
  chmod, "cannot create directory" reports the path truncated at the
  failing ancestor (mkancesdirs '\0' behaviour), -v announces each
  created dir as "created directory 'path'".
- -Z/--context: non-SELinux/SMACK kernels emit the "ignoring
  --context" warning for =CTX only; selinux/smackfs probes via
  /sys/fs paths.
- Differential contract: stdout/stderr/exit code + resulting tree
  modes byte-identical to GNU mkdir 9.4.

## Repository Skill

- Read `.agents/skills/sigmaos-mkdir-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
