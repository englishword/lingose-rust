# Sources and notices for Lingose 1.0.0 binaries

Original Lingose data and notation by **ZHAN Xianjue (詹先觉)**,
https://lingose.com/, licensed under [CC BY 4.0](LICENSE).

The bundled [CLI data-source record](sources/SOURCES.json) and
[data license](sources/LICENSE) document the exact datasets compiled into this
executable. `lingose-cli` builds the `lingose` library with
`default-features = false`, so this binary includes **only** the core
pronunciation/morphology/root-lemma lexicon (`lexicon.bin`) and frequency index
(`frequency.bin`); it physically excludes the library's optional `categories`
(`kind` external vocabulary lists) and `meaning` (`ECDICT`) datasets.
Phonemizer/eSpeak executables and the Python source/review databases are not
distributed with these binaries.

## Data and Unicode

- `IPA` was generated with Phonemizer 3.3.0 (Mathieu Bernard and Hadrien Titeux,
  JOSS 6(68), 3958 (2021), https://github.com/bootphon/phonemizer#licence) and
  eSpeak NG 1.52.0 (the eSpeak NG contributors, based on Jonathan Duddington's
  eSpeak, https://github.com/espeak-ng/espeak-ng/blob/master/COPYING). Their
  executables and source databases are not bundled.
- `IPS`, `ISM` and `root_lemma` are original Lingose work (CC BY 4.0); `IPSM`
  derives from the selected `IPS` and `ISM`.
- Optional library `meaning` (`ECDICT`) and `categories` (`kind`) datasets are
  not compiled into or distributed with this CLI binary.
- Unicode-derived tables retain [Unicode License V3](licenses/unicode/LICENSE.txt)
  and Copyright © 1991-2026 Unicode, Inc.
- Frequency data credits **Frequency List by Fabien Snauwaert**,
  https://frequencylist.com/. The fixed reference supplies no separate
  Frequency List license text; this provenance gap remains recorded pending
  replacement with a permissively licensed frequency dataset. Lingose's
  CC BY 4.0 does not relicense third-party material or resolve this gap.

## Software

The binary calls the Lingose 1.0.0 library (`default-features = false`). Its
enabled Cargo dependency graph and exact versions, features, registry checksums,
license fields and full license file paths are recorded in manifest.json. Each
dependency keeps its own copyright notice and license text under
`licenses/crates/NAME-VERSION/`. Dual-license notices are preserved together,
without replacing distinct authors with one generic MIT license. Build-only
`version_check` is included in the inventory; that does not assert its code is
linked into the runtime.

The Rust 1.93.1 distribution's full
[standard-library copyright/license aggregate](licenses/rust-1.93.1/COPYRIGHT-library.html)
is preserved. This aggregate includes platform-conditional standard-library
components and is broader than an assertion that each component is linked in
each target. Its scope is documented in the
[official Rust copyright record](https://github.com/rust-lang/rust/blob/1.93.1/COPYRIGHT).

Windows/UCRT/Visual C++ Runtime, glibc/libgcc_s/dynamic loaders and macOS system
libraries are runtime prerequisites where applicable; their binaries are not
included in this archive. Read README.md for the tested environments and Windows
runtime prerequisite. Cargo's `libc` crate and the operating system's C runtime
are separate components.
