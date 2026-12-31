//! Pins the `vnixfetch` binary's exit codes and stdout (nixfetch's, before the move).
//! fetch-url / fetch-git need network or git and stay covered by unit tests.

mod support;

const BIN: &str = env!("CARGO_BIN_EXE_vnixfetch");
const ZERO_SRI: &str = "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

bin_case!(hash_flat, ["hash", "fixtures/flat/hello", "--flat"], stdin: None, exit: 0, golden: true);
bin_case!(hash_recursive, ["hash", "fixtures/nar/tree", "--recursive"], stdin: None, exit: 0, golden: true);
bin_case!(hash_missing, ["hash", "fixtures/flat/missing", "--flat"], stdin: None, exit: 2, golden: true);
bin_case!(verify_mismatch, ["verify", "fixtures/flat/hello", "--flat", "--expected", ZERO_SRI], stdin: None, exit: 1, golden: true);
bin_case!(verify_bad_hash, ["verify", "fixtures/flat/hello", "--flat", "--expected", "garbage"], stdin: None, exit: 2, golden: true);
bin_case!(store_path, ["store-path", "--name", "hello", "--hash", ZERO_SRI], stdin: None, exit: 0, golden: true);
bin_case!(usage_error, ["bogus"], stdin: None, exit: 2, golden: false);
bin_case!(hash_default_is_flat, ["hash", "fixtures/flat/hello"], stdin: None, exit: 0, golden: true);
bin_case!(verify_recursive_mismatch, ["verify", "fixtures/nar/tree", "--recursive", "--expected", ZERO_SRI], stdin: None, exit: 1, golden: true);
bin_case!(store_path_recursive, ["store-path", "--name", "hello", "--hash", ZERO_SRI, "--recursive"], stdin: None, exit: 0, golden: true);
// The expected hash is parsed before any network or git: these never leave the process.
bin_case!(fetch_url_bad_hash, ["fetch-url", "https://example.invalid/x", "--hash", "garbage"], stdin: None, exit: 2, golden: true);
bin_case!(fetch_git_bad_hash, ["fetch-git", "https://example.invalid/r.git", "--rev", "HEAD", "--hash", "garbage"], stdin: None, exit: 2, golden: true);
