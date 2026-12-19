# Data sources and attribution

Original Lingose data and notation by **ZHAN Xianjue**, [lingose.com](https://lingose.com/), licensed under [CC BY 4.0](LICENSE).

## Sources

| Data | Feature scope | Source |
| --- | --- | --- |
| `IPA` | Core (bundled in library & `lingose-cli`) | Generated using [Phonemizer](https://github.com/bootphon/phonemizer) and [eSpeak NG](https://github.com/espeak-ng/espeak-ng). |
| `IPS`, `ISM`, `rank`, `root_lemma` | Core (bundled in library & `lingose-cli`) | Original Lingose data. |
| `IPSM` | Core (bundled in library & `lingose-cli`) | Derived from IPS and ISM using Lingose notation. |
| Frequency data | Core (bundled in library & `lingose-cli`) | [Lingose English Frequency List](https://github.com/englishword/lingose-frequency) (`lingose-frequency`, Top 5,000, CC BY 4.0), derived from the [Google Books Ngram Dataset v3](https://books.google.com/ngrams/info) (`20200217`, English `2010–2019` 1-grams) via [`orgtre/google-books-ngram-frequency`](https://github.com/orgtre/google-books-ngram-frequency). |
| `meaning_en` | Optional `meaning` feature (default in library; excluded from `lingose-cli`) | Adapted from [ECDICT](https://github.com/skywind3000/ECDICT) with extensive rewriting. |
| `meaning_zh` | Optional `meaning` feature (default in library; excluded from `lingose-cli`) | Translated from the English meanings. |
| `kind` | Optional `categories` feature (default in library; excluded from `lingose-cli`) | Primarily original Lingose data; some labels were rebuilt with reference to external vocabulary lists. |

Verified local tool versions: **Phonemizer 3.3.0**, **eSpeak NG 1.52.0**.

## Upstream credits

- **Phonemizer:** Mathieu Bernard and Hadrien Titeux, [JOSS 6(68), 3958 (2021)](https://doi.org/10.21105/joss.03958). [Software license](https://github.com/bootphon/phonemizer#licence).
- **eSpeak NG:** the eSpeak NG contributors, based on Jonathan Duddington's eSpeak. [Software license](https://github.com/espeak-ng/espeak-ng/blob/master/COPYING).
- **ECDICT:** Copyright (c) 2025 Linwei. [MIT license](https://github.com/skywind3000/ECDICT/blob/master/LICENSE).
- **Google Books Ngram Dataset (Version 3 / `20200217`, English `2010–2019` 1-grams) via `orgtre/google-books-ngram-frequency`:** Underlying corpus by Google LLC ([info](https://books.google.com/ngrams/info), [datasets index](https://storage.googleapis.com/books/ngrams/books/datasetsv3.html)), pre-aggregated by [`orgtre/google-books-ngram-frequency`](https://github.com/orgtre/google-books-ngram-frequency) (commit `e20471c15a758be3362b16d07870b34df4f7ccc3`), licensed under [CC BY 3.0](third_party/google-books-ngram/CC-BY-3.0.txt) (<https://creativecommons.org/licenses/by/3.0/>). Changes made in [`lingose-frequency`](https://github.com/englishword/lingose-frequency): merged cleaned 1-gram and POS counts, filtered OCR/noise tokens, grouped inflections under canonical ASCII lemmas with standard English capitalization, completed regular paradigms, and exported Top 5,000 continuous ranks as RFC 4180 CSV. Neither Google nor `orgtre` is affiliated with, sponsors, or endorses Lingose or its derivative frequency list.

Third-party works retain their own licenses.

## Bundled data and Unicode notices

The offline resources retain the fixed [data source record](data/SOURCES.json),
[upstream notices](data/UPSTREAM-SOURCES.md) and [data license](data/LICENSE).
Phonemizer and eSpeak NG produced source IPA; their executables and source
databases are not required at runtime. No Python review/source database is shipped.

Frequency data (`data/frequency.bin`) is built from the CC BY 4.0
[Lingose English Frequency List (`lingose-frequency`)](https://github.com/englishword/lingose-frequency)
and preserves the verbatim [CC BY 3.0 legal code](third_party/google-books-ngram/CC-BY-3.0.txt)
for its Google Books Ngram Dataset v3 / `orgtre/google-books-ngram-frequency`
upstream. Some external category lists in the optional `categories` feature
(`data/categories.bin`) lack per-label source/license records; `lingose-cli`
builds `lingose` with `default-features = false`, physically excluding
`data/categories.bin` (`kind`) and `data/meaning.bin` (`ECDICT`) from the CLI
executable. Lingose's CC BY 4.0 declaration does not relicense third-party
material.

The query and annotation Unicode tables derive from the pinned CPython 3.12 /
Unicode 15.0 behavior. Preserve the bundled [Unicode License V3](third_party/unicode/LICENSE.txt),
including **Copyright © 1991-2026 Unicode, Inc.** The
[distribution provenance record](docs/distribution-provenance.json) retains its
historical identity and loader dependency snapshot; it is not an inventory of
the new CLI's dependencies.

## Library software dependencies (1.1.0)

The current workspace `Cargo.lock` and local dependency manifests were checked
with the default features used by the library. These are software licenses,
separate from the project/data license:

| Dependency | Locked version | Manifest license |
| --- | --- | --- |
| `sha2` (direct) | 0.10.9 | MIT OR Apache-2.0 |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 |
| `digest` | 0.10.7 | MIT OR Apache-2.0 |
| `block-buffer` | 0.10.4 | MIT OR Apache-2.0 |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 |
| `generic-array` | 0.14.7 | MIT |
| `typenum` | 1.20.1 | MIT OR Apache-2.0 |
| `version_check` (build dependency) | 0.9.5 | MIT/Apache-2.0 |
| `libc` (conditional) | 0.2.190 | MIT OR Apache-2.0 |

`version_check`'s license field above preserves its manifest spelling.
Of the five planned release targets, `libc` is enabled by `cpufeatures` on
aarch64 Linux/macOS; the x86_64 targets use the other nine external dependencies.
Target dependency resolution was inspected offline; this is not target build or
execution evidence. Cargo handles the dependency sources and their own license
files; a standalone binary distribution must also retain its required notices.
The CLI's argument/JSON dependencies are declared separately in its source notices.
