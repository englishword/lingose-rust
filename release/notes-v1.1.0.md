# Lingose 1.1.0

Offline English word queries and IPS text annotation for the
[IPSM Approach](https://lingose.com/), by ZHAN Xianjue.

- Replaces the previous third-party frequency list with the original CC BY 4.0
  [Lingose English Frequency List (`lingose-frequency`)](https://github.com/englishword/lingose-frequency)
  (Top 5,000 continuous ranks, 12,048 word forms), synchronized from Python
  Lingose 1.1.0 (`runtime.sqlite`), and updates the effective `--skip-top` /
  `annotate_ips_skip` upper bound from `5062` to `5000` (larger values remain
  accepted and clamp to `5000`).
- Splits optional `meaning` (`ECDICT`) and `categories` (`kind`) library
  datasets behind Cargo default features (`default = ["meaning", "categories"]`)
  and builds `lingose-cli` with `default-features = false`, physically excluding
  unused `meaning.bin` and `categories.bin` from the CLI binary and standalone
  release archives while keeping all 18 library public APIs unchanged under
  default features.
- Keeps the 50,335-word lexicon, 24 library category lists, six-field CLI `word`
  output (`word`, `ipa`, `ips`, `ism`, `ipsm`, `root_lemma`), `annotate` options
  and exit-code contract unchanged from 1.0.0.
- Resolves all previously recorded CLI data-provenance gaps: includes the
  verbatim CC BY 3.0 legal code (`licenses/google-books-ngram/CC-BY-3.0.txt`)
  for the Google Books Ngram Dataset v3 (`20200217`, English `2010–2019`
  1-grams) / `orgtre/google-books-ngram-frequency` upstream of
  `lingose-frequency`, with `"unresolved_provenance": []` in archive metadata.
- The library and CLI bundle the dictionary; runtime requires no Python, Node,
  Cargo, configuration or extra data download.
- Both `lingose 1.1.0` and `lingose-cli 1.1.0` are published on crates.io.
  With Rust/Cargo 1.85 or newer: `cargo install lingose-cli --version 1.1.0 --locked`.

Download the archive for Windows x86_64, Linux x86_64/aarch64 GNU, or macOS
Intel/Apple Silicon. Verify its SHA-256 against `SHA256SUMS`, extract it and read
the enclosed README. Run `lingose --help`, `lingose word apple --json`, or
`lingose annotate --text "Abandon the book."`. Keep the included licenses and
source notices when redistributing.

Five targets are built and tested on native GitHub runners, including a separate
download/extraction job and an MSRV 1.85 verification job. This does not establish
compatibility with older OS versions. Windows requires a compatible Microsoft
Visual C++ v14 x64 Runtime and Windows/UCRT components. Linux requires system
glibc/libgcc_s; macOS uses libSystem. macOS binaries are not Developer ID signed
or notarized; Gatekeeper acceptance is unverified.

Project license: CC BY 4.0 (original Lingose data, notation and first-party
code/CLI, matching https://lingose.com/about/). Third-party materials retain
their own licenses; neither Google nor `orgtre` is affiliated with, sponsors, or
endorses Lingose. See the archive's `SOURCES.md`, `sources/SOURCES.json` and
`licenses/` directory for complete notices.
