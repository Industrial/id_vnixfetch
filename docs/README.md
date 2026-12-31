# id_vnixfetch documentation

- [README](../README.md): what vnixfetch does, install, usage, exit codes, examples.
- [AGENTS.md](../AGENTS.md): layout, commands, rules, gotchas, releases.

## Design in short

- **Algebra**: flat SHA-256 of bytes, NAR serialisation (sorted entries, executables and
  symlinks as Nix writes them) and its SHA-256, digests parsed from SRI, hex, nix32 and the
  compressed store-path form.
- **Capabilities**: `Http` (async reqwest), `Git` (a `tokio::process` git killed when an
  attempt is dropped), `PathIo`; fakes (`MemFs`, `FakeHttp`, `FakeGit`) behind
  `test-support` for dependents' tests.
- **Resilience**: `with_retry` retries transient failures on an exponential, jittered
  schedule inside per-attempt and overall timeouts; a hash mismatch is never retried.
- **Exit codes**: only a mismatch exits 1, so scripts can tell "wrong hash" from "could not
  check".
