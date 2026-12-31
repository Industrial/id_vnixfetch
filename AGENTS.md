# Agent instructions

id_vnixfetch is one small tool in its own repository: a crate (`id_vnixfetch`, binary
`vnixfetch`) and a flake (package, overlay, checks), made from
[id_vtemplate](https://github.com/Industrial/id_vtemplate). It is part of the `id_v*`
tools kept on each other's latest releases by
[equilibrium](https://github.com/Industrial/equilibrium).

## What the tool is for

Checking fixed-output fetches against their declared hashes: hashing files and trees
(flat, NAR), verifying digests in every form Nix prints, downloading URLs and checking out
git revs with retries and timeouts, and naming the resulting store path. It came out of
Industrial/assay (crate `nixfetch`) on 2026-12-31 with its history. Not to be confused
with id_vfetch, a different tool.

It must never write to the Nix store, unpack archives, or leave a staging directory
behind. Store paths are id_vdrv's; do not compute them here.

## Layout

| Path | What |
|------|------|
| `src/lib/nar.rs`, `ingest.rs`, `hash_parse.rs`, `verify.rs` | NAR serialisation and hashing, digest forms, verification |
| `src/lib/caps.rs`, `live.rs`, `fake.rs` | The capabilities (`Http`, `Git`, `PathIo`), their live adapters and fakes |
| `src/lib/resilience.rs` | Retries and timeouts (`RetryPolicy`, `with_retry`) |
| `src/lib/commands.rs`, `error.rs` | The commands as effects and their reports; the errors and exit codes |
| `src/main.rs` | The CLI (clap) |
| `tests/bin_contract.rs`, `tests/support/`, `tests/golden/` | The binary's pinned behaviour |
| `fixtures/` | Flat files, a NAR tree, a git tree |
| `coverage.toml` | `min = N`, the coverage gate's minimum; nothing else is allowed in it |
| `nix/package.nix` | The package, from `Cargo.lock` alone (no generated Cargo.nix) |
| `devenv.nix` | The development environment; `flake.nix` never imports it |
| `moon.yml`, `.moon/workspace.yml` | The gates as moon tasks with their inputs; the cache shared across worktrees |
| `bin/onboard` | GitHub settings, topic and the `main` ruleset (`.github/rulesets/main.json`) |
| `docs/` | The documentation; `docs/README.md` is its index |

## Commands

Run everything through devenv; nothing else is assumed on PATH.

```sh
devenv shell -- check       # fmt, clippy -D warnings, every test, cargo package
devenv shell -- check-nix   # alejandra, nix flake check (the package with its tests)
devenv shell -- bdd         # every test: unit tests and the binary's contract
devenv shell -- lint        # cargo fmt --check, clippy -D warnings, rustdoc -D warnings
devenv shell -- docs        # fails while a `<!-- fill -->` is left in the Markdown
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

CI runs seven jobs, all required on `main` once `bin/onboard` has applied the ruleset:
devenv, flake, reproduce, gitleaks, coverage, bdd, lint. The names are id_vtemplate's;
in this Rust crate `bdd` runs `cargo test` and `lint` runs fmt, clippy and rustdoc.

The gates are moon tasks (`moon.yml`, project `repo`); the devenv scripts only run
`moon run repo:<gate>`. A gate whose inputs match a run in this checkout or in any git
worktree of it (`.moon/workspace.yml` shares the cache) is replayed instead of run again.
A gate that reads a file its `inputs` do not list can pass stale: add the file to
`moon.yml`. `moon run repo:<gate> --force` re-runs one regardless. Agents run cargo and
nix through the shared build slot: `bash ~/.dotfiles/.tmp/vtools/build-slot.sh devenv shell -- <gate>`.

## Tests

Unit tests live next to the code (`#[cfg(test)] mod tests`); the binary's exit codes and
stdout are pinned by `tests/bin_contract.rs` (harness `tests/support/`) against
`tests/golden/<case>.stdout`. Re-bless with `BLESS=1 cargo test --test bin_contract`,
then read the diff: a golden is a contract. The pre-commit hook `test-fast` runs the unit
tests under `systemd-run --user --scope -p MemoryMax=8G` (`VBDD_HOOK_WRAP` replaces it).

## Coverage

Line coverage is gated in CI (the `coverage` job, [id_vcov](https://github.com/Industrial/id_vcov)
at flake.nix's pin) at `coverage.toml`'s `min`. There are no exclusions and none may be
added. A path without a test seam gets a capability with a live and an in-memory
implementation, not an exception. The value may only rise.

## Rules

- Rust on id_effect 0.13, pinned exactly (`=0.13.0`, with id_effect_cli), like every id_v*
  crate: types from two id_effect versions do not unify. Never move to 0.14 alone.
- Decisions are plain functions; effects only read and write, through capabilities.
  No hand-rolled loops, timers or retries around effects: `Stream`, `Queue` and
  `Schedule` have them.
- Every public item has a doc comment (`missing_docs` is a warning, clippy runs with
  `-D warnings`).
- `Cargo.lock` is committed and is what Nix builds from. Never hand-edit it.
- Commits are conventional (`feat:`, `fix:`, `chore:` …): equilibrium picks the next
  release version from them. A breaking change is `feat!:` with a `BREAKING CHANGE:` footer.

## Releases

A tag `vX.Y.Z` is a release. `publish.yml` checks the tag against Cargo.toml's version,
creates the GitHub Release, attaches the binary, .crate, SBOM and build provenance, and
publishes to crates.io (`CARGO_REGISTRY_TOKEN` for the first publish, Trusted Publishing
after). equilibrium opens the release pull request from the conventional commits and tags
its merge. Flake consumers pin the tag (`github:Industrial/id_vnixfetch/vX.Y.Z`), and
equilibrium moves that pin.

## Gotchas

- `reqwest` is the async client on purpose: the program runs on id_effect's tokio executor,
  where `reqwest::blocking` panics.
- The bin contract never touches the network: `fetch-url` and `fetch-git` cases fail on the
  expected hash first. Real fetches are covered by unit tests over the fakes.
- The 32-char compressed hash form and `store-path` follow Nix's base32 (through id_vdrv);
  nixfetch 0.x had them MSB-first. Check expected paths with `nix eval`, never with this
  crate.
