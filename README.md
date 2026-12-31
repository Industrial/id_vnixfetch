# id_vnixfetch

Crate `id_vnixfetch`, binary `vnixfetch`: fixed-output fetches (`fetchurl`, `fetchgit`)
downloaded and checked against the hash a Nix expression declares, plus flat and NAR
SHA-256 hashing and the store path a fixed-output derivation will get, on
[id_effect](https://crates.io/crates/id_effect) 0.13. Formerly the `nixfetch` crate of
Industrial/assay (now [id_vassay](https://github.com/Industrial/id_vassay)).

## What it does

A pinned fetch is correct when the bytes behind the URL or git rev hash to what the
expression says. `vnixfetch` answers that without Nix: it hashes a file (flat) or a tree
(NAR, as `nix hash path` does), checks a digest in any form Nix prints (SRI, 64-char hex,
52-char nix32, 32-char compressed), downloads or checks out and verifies, and computes the
resulting store path with [id_vdrv](https://github.com/Industrial/id_vdrv).

## Install

```sh
nix run github:Industrial/id_vnixfetch -- --help    # or as a flake input, tag-pinned
cargo install id_vnixfetch
```

As a library: `nixfetch = { package = "id_vnixfetch", version = "=0.1.0" }` keeps
`nixfetch::…` paths. Pin `id_effect = "=0.13.0"` too.

## Usage

```sh
vnixfetch hash [--flat | --recursive] PATH            # flat is the default
vnixfetch verify --expected HASH [--flat | --recursive] PATH
vnixfetch fetch-url URL --hash HASH [--out FILE] [--name NAME]
vnixfetch fetch-git URL --rev REV --hash HASH [--dest DIR] [--name NAME]
vnixfetch store-path --name NAME --hash HASH [--recursive] [--store-dir DIR]
```

Exit codes: `0` a match or success; `1` a hash mismatch, and only that; `2` every other
failure (io, parse, http, git, timeout) and usage errors; `101` a defect; `130` Ctrl-C
(the `fetch-git` staging directory is removed however the run ends).

## Configuration

None: everything is a flag. `fetch-url` and `fetch-git` retry transient failures three
times (100 ms exponential backoff, jittered) within a 30 s per-attempt and 120 s overall
timeout. `fetch-git` needs `git` on `PATH`.

## Examples

```sh
$ vnixfetch hash fixtures/flat/hello
{
  "hex": "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
  "nix32": "094qif9n4cq4fdg459qzbhg1c6wywawwaaivx0k0x8xhbyx4vwic",
  "sri": "sha256-LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ="
}
$ vnixfetch store-path --name hello --hash sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA= \
    | jq -r .path
/nix/store/74vpmc7rj37qfw5j1hkkv535b13pr2bl-hello
```

The store path is the `outPath` `nix eval` gives the same flat fixed-output derivation.

## How it works

Pure hash, NAR and verify algebra; every effect through id_effect capabilities (`Http`,
`Git`, `PathIo`), with the live adapters in `src/lib/live.rs` and in-memory fakes behind the
`test-support` feature. The exit-code edge is [id_vnixq](https://github.com/Industrial/id_vnixq)'s.
See [docs/README.md](docs/README.md).

## Development

`devenv shell -- check`, `bdd`, `lint`, `docs`, `coverage`, and `devenv test` (CI's gate).
The binary's behaviour is pinned in `tests/bin_contract.rs` against `tests/golden/`;
re-bless with `BLESS=1 cargo test --test bin_contract`.

The crate is Rust as it left assay; a port to Voltaic, and its tests to id_vbdd
scenarios, is the next step of the id_v* standard. Out of scope: realising or registering
store paths, unpacking tarballs, and evaluating Nix.
