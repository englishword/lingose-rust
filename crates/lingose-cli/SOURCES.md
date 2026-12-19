# Data sources and attribution

Original Lingose data and notation by **ZHAN Xianjue**, [lingose.com](https://lingose.com/), licensed under [CC BY 4.0](LICENSE).

## Sources bundled in `lingose-cli`

`lingose-cli` depends on `lingose` with `default-features = false` (core lexicon
only). The CLI executable bundles only the core pronunciation, morphology,
root-lemma and frequency resources below; it physically excludes the library's
optional `categories` (`kind` external vocabulary lists) and `meaning` (`ECDICT`)
datasets.

| Data | Source |
| --- | --- |
| `IPA` | Generated using [Phonemizer](https://github.com/bootphon/phonemizer) and [eSpeak NG](https://github.com/espeak-ng/espeak-ng). |
| `IPS`, `ISM`, `root_lemma` | Original Lingose data. |
| `IPSM` | Derived from IPS and ISM using Lingose notation. |
| Frequency data | [Lingose English Frequency List](https://github.com/englishword/lingose-frequency) (`lingose-frequency`, Top 5,000, CC BY 4.0), derived from the [Google Books Ngram Dataset v3](https://books.google.com/ngrams/info) (`20200217`, English `2010–2019` 1-grams) via [`orgtre/google-books-ngram-frequency`](https://github.com/orgtre/google-books-ngram-frequency). |

Verified local tool versions: **Phonemizer 3.3.0**, **eSpeak NG 1.52.0**.

## Upstream credits

- **Phonemizer:** Mathieu Bernard and Hadrien Titeux, [JOSS 6(68), 3958 (2021)](https://doi.org/10.21105/joss.03958). [Software license](https://github.com/bootphon/phonemizer#licence).
- **eSpeak NG:** the eSpeak NG contributors, based on Jonathan Duddington's eSpeak. [Software license](https://github.com/espeak-ng/espeak-ng/blob/master/COPYING).
- **Google Books Ngram Dataset (Version 3 / `20200217`, English `2010–2019` 1-grams) via `orgtre/google-books-ngram-frequency`:** Underlying corpus by Google LLC ([info](https://books.google.com/ngrams/info), [datasets index](https://storage.googleapis.com/books/ngrams/books/datasetsv3.html)), pre-aggregated by [`orgtre/google-books-ngram-frequency`](https://github.com/orgtre/google-books-ngram-frequency) (commit `e20471c15a758be3362b16d07870b34df4f7ccc3`), licensed under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) ([bundled legal code](https://github.com/englishword/lingose-rust/blob/main/crates/lingose/third_party/google-books-ngram/CC-BY-3.0.txt)). Changes made in [`lingose-frequency`](https://github.com/englishword/lingose-frequency): merged cleaned 1-gram and POS counts, filtered OCR/noise tokens, grouped inflections under canonical ASCII lemmas with standard English capitalization, completed regular paradigms, and exported Top 5,000 continuous ranks as RFC 4180 CSV. Neither Google nor `orgtre` is affiliated with, sponsors, or endorses Lingose or its derivative frequency list.

Third-party works retain their own licenses.

## CLI software dependencies

The CLI calls `lingose` **1.1.0** with `default-features = false`, which owns the
bundled core lexicon (`data/lexicon.bin`), frequency index (`data/frequency.bin`),
Unicode tables, queries and annotation, while excluding `data/meaning.bin` and
`data/categories.bin`. Retain the
[library's data and software notices](https://github.com/englishword/lingose-rust/blob/main/crates/lingose/SOURCES.md)
and the verbatim [CC BY 3.0 legal code](https://github.com/englishword/lingose-rust/blob/main/crates/lingose/third_party/google-books-ngram/CC-BY-3.0.txt)
for the Google Books Ngram / `orgtre` upstream of `lingose-frequency`. Every data
and software component compiled into the CLI executable carries an explicit,
redistribution-permissive license. Lingose's CC BY 4.0 declaration does not
relicense third-party material.
Unicode-derived tables retain
[Unicode License V3](https://github.com/englishword/lingose-rust/blob/main/crates/lingose/third_party/unicode/LICENSE.txt)
and **Copyright © 1991-2026 Unicode, Inc.**

In addition to the library's `sha2` dependency closure, the CLI uses
[Clap](https://github.com/clap-rs/clap) for arguments and
[serde_json](https://github.com/serde-rs/json) for JSON. The current workspace
`Cargo.lock` and local dependency manifests were checked with the enabled
features (`std`, `help`, `usage`, `error-context` for Clap; default serde_json):

| Additional dependency | Locked version | Manifest license |
| --- | --- | --- |
| `clap` (direct), `clap_builder` | 4.6.7 | MIT OR Apache-2.0 |
| `clap_lex` | 1.1.1 | MIT OR Apache-2.0 |
| `anstyle` | 1.0.14 | MIT OR Apache-2.0 |
| `serde_json` (direct) | 1.0.154 | MIT OR Apache-2.0 |
| `serde_core` | 1.0.229 | MIT OR Apache-2.0 |
| `itoa` | 1.0.18 | MIT OR Apache-2.0 |
| `memchr` | 2.8.3 | Unlicense OR MIT |
| `zmij` | 1.0.23 | MIT |

These nine extra crates plus the library closure total 18 external crates on the
three planned x86_64 targets and 19 on aarch64 Linux/macOS (conditional `libc`).
Other lockfile entries can belong to disabled features/target conditions; the
lockfile is not a list of everything compiled into the binary. Offline target
dependency resolution is separate from target build and execution acceptance.

Dependency licenses remain separate from Lingose's CC BY 4.0. Cargo handles
dependency source/license files during source installation; standalone release
assets must include applicable notices and license texts in their own stage.
No new CLI dependencies have been added to the preserved historical loader or
distribution provenance records.
