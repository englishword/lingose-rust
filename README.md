# Lingose Rust

Offline English word queries and plain-text IPS annotation for the
[IPSM Approach](https://lingose.com/) to pronunciation, spelling and meaning.
This workspace contains the [lingose library](crates/lingose/README.md) and
[lingose-cli](crates/lingose-cli/README.md); the executable is named `lingose`.
Source repository: [englishword/lingose-rust](https://github.com/englishword/lingose-rust).

**The library `lingose 1.0.0` and `lingose-cli 1.0.0` sync the Python Lingose 1.0.0 lexicon.**
Version 1.0.0 updates the bundled dictionary (including 12,007 IPS, 6,885 ISM,
16,113 IPSM, 5,634 root-lemma updates and reordered category lists) while keeping
the Rust library public API, `LNGIDX01` v1 binary layout and six-field CLI output
contract unchanged from 0.2.0.
[GitHub Release v1.0.0](https://github.com/englishword/lingose-rust/releases/tag/v1.0.0)
provides five platform archives and SHA256SUMS.

## Command line

Install with Rust/Cargo 1.85 or newer:

```sh
cargo install lingose-cli --version 1.0.0 --locked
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

Chocolatey community package `lingose` is approved for `0.2.0`, and the `1.0.0`
package source is validated in CI and packed for community upload (`choco install lingose`
will reflect `1.0.0` once uploaded and approved). WinGet `1.0.0` manifests have been
submitted via [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)
and await community review and indexing.
See [channel instructions and acceptance](docs/cli-package-channels.md) for
runtime requirements, explicit Homebrew trust where required, platform scope,
maintenance and the current verification status.

## Rust library

Add this to your application's `Cargo.toml`:

```toml
[dependencies]
lingose = "1.0.0"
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
the [1.0.0 contract](crates/lingose/docs/rust-api.md) gives exact signatures and
the Python correspondence. The CLI's six-field query does not limit library APIs.

**Breaking change from 0.1.0:** replace
`annotate_ips_with_skip_top(text, skip_top)` with
`annotate_ips_skip(text, skip_top)`. The old name has been removed without an
alias; `annotate_ips(text)` still uses zero. Other library behavior is retained.
See [migration details](crates/lingose/docs/rust-api.md#from-010).

## Offline data and validation

The library bundles 50,335 word entries, 24 categories and 10,620 frequency keys.
Builds and first use never download lexicon data. Cargo dependencies must be
available for an offline build; runtime needs no Python, Node, SQLite installation,
configuration or adjacent source checkout. Resources are validated and indexed
once, then shared across calls and threads. Only the CLI binary is needed to run
the built command.

Edition 2024, MSRV 1.85. For `1.0.0`, the workspace passed 131 Rust tests and
7 doctests locally on Windows x86_64 MSVC (Rust 1.93.1), MSRV `1.85.0` CI checks
(`clippy -D warnings`, `test`, `test --doc`, `doc` on `ubuntu-24.04`), a full
differential comparison of 1,862,690 public results against Python Lingose `1.0.0`
with zero differences, warmed-process release performance budgets, 26 CLI process
scenarios (182 processes), and five-platform native CI builds plus source-free
downloaded-archive verification (`v1.0.0` public Release Run `49056754844`,
[receipt](docs/cli-github-release-1.0.0-verification.json)). Fresh crates.io
library consumption (`lingose = "=1.0.0"`) and CLI installation
(`cargo install lingose-cli --version 1.0.0 --locked`) passed online and offline
on Windows x86_64 alongside 25 scenarios for the public `v1.0.0` Release binary.
Four-channel native CI acceptance (WinGet, Scoop, Chocolatey, Homebrew on Intel
and Apple Silicon) passed on Run `49057578734`. Historical `0.2.0` acceptance
records remain preserved in [workspace acceptance](docs/cli-workspace-acceptance.md),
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
