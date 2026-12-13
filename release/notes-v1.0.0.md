# Lingose 1.0.0

Offline English word queries and IPS text annotation for the
[IPSM Approach](https://lingose.com/), by ZHAN Xianjue.

- Synchronizes the bundled lexicon with Python Lingose 1.0.0 (`runtime.sqlite`),
  incorporating 12,007 IPS, 6,885 ISM, 16,113 IPSM and 5,634 root-lemma updates
  plus updated business ordering across all 24 category lists.
- Keeps the Rust library public API, `LNGIDX01` v1 binary layout and six-field
  CLI `word` output (`word`, `ipa`, `ips`, `ism`, `ipsm`, `root_lemma`) and
  `annotate` contract unchanged from 0.2.0.
- The library and CLI bundle the dictionary; runtime requires no Python, Node,
  Cargo, configuration or extra data download.
- Both `lingose 1.0.0` and `lingose-cli 1.0.0` are published on crates.io.
  With Rust/Cargo 1.85 or newer: `cargo install lingose-cli --version 1.0.0 --locked`.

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

Project license: CC BY 4.0. Third-party materials retain their own licenses.
Included notices disclose the existing Frequency List independent-license gap
and incomplete per-category source/license provenance. Project licensing does
not relicense those materials. See the archive's SOURCES and notices for details.
