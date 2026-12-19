# Lingose Rust

Offline English word queries and plain-text IPS annotation for the
[IPSM Approach](https://lingose.com/) to pronunciation, spelling and meaning.
This workspace contains the [lingose library](crates/lingose/README.md) and
[lingose-cli](crates/lingose-cli/README.md); the executable is named `lingose`.
Source repository: [englishword/lingose-rust](https://github.com/englishword/lingose-rust).

**The library `lingose 1.1.0` and `lingose-cli 1.1.0` sync Python Lingose 1.1.0
and resolve all CLI data-provenance gaps.**
Version 1.1.0 replaces the third-party frequency list with the original CC BY 4.0
[Lingose English Frequency List (`lingose-frequency`)](https://github.com/englishword/lingose-frequency)
(Top 5,000 continuous ranks, 12,048 word forms; `skip_top` upper bound updated
from `5062` to `5000`, with larger values still clamping to `5000`), and splits
optional `meaning` (`ECDICT`) and `categories` (`kind`) datasets behind Cargo
default features (`default = ["meaning", "categories"]`) so `lingose-cli` builds
with `default-features = false` and physically excludes unused datasets from the
CLI executable and standalone release archives. The 50,335-word lexicon, all 18
default library public APIs and the six-field CLI output contract remain
unchanged from 1.0.0.
[GitHub Release v1.1.0](https://github.com/englishword/lingose-rust/releases/tag/v1.1.0)
provides five verified platform archives and `SHA256SUMS` (Release ID `488828520`,
[receipt](docs/cli-github-release-1.1.0-verification.json)).

## Command line

Install with Rust/Cargo 1.85 or newer:

```sh
cargo install lingose-cli --version 1.1.0 --locked
```

The usual unpinned command is `cargo install lingose-cli`. For the current
checkout, build from the workspace root after preparing Cargo dependencies:

```sh
cargo build --offline --locked -p lingose-cli
```

Add `target/debug` to PATH or invoke `target/debug/lingose` directly
(`target/debug/lingose.exe` on Windows). Then:

```sh
lingose word hello
lingose word hello --json
lingose annotate "This is an English word."
lingose annotate --skip-top 1000 "This is an English word."
lingose annotate --input input.txt --json -o output.json
lingose --help
lingose annotate --help
```

For a UTF-8 file, `lingose annotate input.txt` automatically reads an existing
regular file. Use `--text "input.txt"` to annotate the same name as text.
Without an input argument, `annotate` reads stdin until EOF:

```powershell
"hello world" | lingose annotate
```

```sh
printf 'the\napple' | lingose annotate
```

Word output contains only `word`, `ipa`, `ips`, `ism`, `ipsm` and `root_lemma`.
Pronunciations are independent arrays; optional fields are strings or null.
Annotation JSON contains only the strings `text` and `annotate`. Plain annotation
adds no newline; `-o` writes the chosen format to a file with no duplicate stdout.
Diagnostics go to stderr. Exit codes are 0 for success, including unknown words
and help/version, 2 for invalid arguments, and 1 for I/O or resource failures.
See the [CLI guide](crates/lingose-cli/README.md) for all options, output overwrite
behavior, UTF-8 shell setup and errors. Pipelines can change input bytes;
`--input`/`-o` avoid shell decoding and re-encoding. Plain annotation output
preserves the input's line endings; JSON escapes them inside strings.

## Package managers

This repository also supplies a custom Scoop bucket (Windows x64) and a custom
Homebrew tap (macOS Intel/Apple Silicon):

```powershell
# Requires the Microsoft Visual C++ v14 x64 Runtime.
scoop bucket add lingose https://github.com/englishword/lingose-rust
scoop install lingose/lingose
```

```sh
brew tap englishword/lingose https://github.com/englishword/lingose-rust
brew install englishword/lingose/lingose
```

Chocolatey community package `lingose` is approved for `0.2.0`, and `1.1.0` has
been uploaded (`HTTP 201 Created`) and is awaiting Chocolatey moderation
(`choco install lingose` will serve `1.1.0` once approved). WinGet PR
[microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)
has been updated to `1.1.0` (`license/cla` and steps 01–07 passed, stale/feedback
labels cleared, Policy 2.2 compliance response posted) and awaits installation
validation and maintainer review.
See [channel instructions and acceptance](docs/cli-package-channels.md) for
runtime requirements, explicit Homebrew trust where required, platform scope,
maintenance and the current verification status.

## Rust library

Add this to your application's `Cargo.toml`:

```toml
[dependencies]
lingose = "1.1.0"
```

In the current checkout, use a path dependency on `crates/lingose` instead.

```rust
fn main() -> lingose::Result<()> {
    println!("{:?}", lingose::ipa("apple")?);
    println!("{:?}", lingose::ipsm("running")?);
    println!("{:?}", lingose::meaning_with_lang("apple", "zh")?);
    println!("{}", lingose::annotate_ips("The apple and the hour.")?);
    println!("{}", lingose::annotate_ips_skip("Abandon the book.", 1000)?);
    Ok(())
}
```

The library also provides IPS, ISM, saved root lemmas, English meanings,
category membership, complete ordered category lists and registered labels.
The [library guide](crates/lingose/README.md) covers every API, default and error;
the [1.1.0 contract](crates/lingose/docs/rust-api.md) gives exact signatures and
the Python correspondence. The CLI's six-field query does not limit library APIs.

**Breaking change from 0.1.0:** replace
`annotate_ips_with_skip_top(text, skip_top)` with
`annotate_ips_skip(text, skip_top)`. The old name has been removed without an
alias; `annotate_ips(text)` still uses zero. Other library behavior is retained.
See [migration details](crates/lingose/docs/rust-api.md#from-010).

## Offline data and validation

The library bundles 50,335 word entries, 24 categories and 12,048 frequency keys
(Top 5,000 ranks from `lingose-frequency`). With `default-features = false`
(used by `lingose-cli`), only the core lexicon and frequency index are compiled
in, omitting optional `meaning` (`ECDICT`) and `categories` (`kind`) datasets.
Builds and first use never download lexicon data. Cargo dependencies must be
available for an offline build; runtime needs no Python, Node, SQLite installation,
configuration or adjacent source checkout. Resources are validated and indexed
once, then shared across calls and threads. Only the CLI binary is needed to run
the built command.

Edition 2024, MSRV 1.85. For `1.1.0`, the workspace passed all Rust tests across
four feature combinations and 7 doctests locally on Windows x86_64 MSVC (Rust
1.93.1), MSRV `1.85.0` CI checks (`clippy -D warnings`, `test`, `test --doc`,
`doc` on `ubuntu-24.04`), a full differential comparison of 1,862,691 public
results against Python Lingose `1.1.0` with zero differences, warmed-process
release performance budgets, 26 CLI process scenarios (182 processes), and
five-platform native CI builds plus core-only binary payload guards and
source-free downloaded-archive verification (`v1.1.0` public Release Run
`50452285918`, [receipt](docs/cli-github-release-1.1.0-verification.json)).
Fresh crates.io library consumption (`lingose = "=1.1.0"`, `docs.rs` `doc_status:
true`) and CLI installation (`cargo install lingose-cli --version 1.1.0 --locked`)
passed online and offline on Windows x86_64 alongside core-only binary checks and
25 scenarios for the public `v1.1.0` Release binary. Four-channel native CI
acceptance (WinGet, Scoop, Chocolatey, Homebrew on Intel and Apple Silicon)
passed on Run `50453465153`. Historical `1.0.0` and `0.2.0` acceptance records
remain preserved in [1.0.0 release receipt](docs/cli-github-release-1.0.0-verification.json),
[workspace acceptance](docs/cli-workspace-acceptance.md),
[CI verification](docs/cli-release-ci.md), [binary assets](docs/cli-binary-assets.md),
[publication record](docs/cli-github-release.md) and
[final acceptance](docs/cli-final-acceptance.md).

## License and credits

Original Lingose data and notation by **ZHAN Xianjue**,
[lingose.com](https://lingose.com/). Project license: [CC BY 4.0](LICENSE).
Retain the [source credits](SOURCES.md) and each third party's own license.
Current software dependencies and data provenance boundaries are recorded
separately for the [library](crates/lingose/SOURCES.md) and
[CLI](crates/lingose-cli/SOURCES.md).
