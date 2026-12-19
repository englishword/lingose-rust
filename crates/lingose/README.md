# Lingose for Rust

`lingose` is a Rust library for the [IPSM Approach](https://lingose.com/) to
English pronunciation, spelling and meaning. Version **1.1.0** synchronizes
Python Lingose 1.1.0 (replacing the frequency index with the CC BY 4.0
[Lingose English Frequency List (`lingose-frequency`)](https://github.com/englishword/lingose-frequency),
Top 5,000 ranks / 12,048 word forms, updating the `skip_top` upper bound to
`5000`) and puts optional `meaning` and `categories` datasets behind Cargo
default features (`default = ["meaning", "categories"]`) while keeping all 18
default public Rust APIs unchanged. The explicit annotation entry point is
`annotate_ips_skip(text, skip_top)`.

## Add the library

Rust/Cargo **1.85 or newer** is required (edition 2024). Add this dependency to
your application's `Cargo.toml`:

```toml
[dependencies]
lingose = "1.1.0"
```

For the current checkout, use a path dependency on its `crates/lingose` directory.
To use the command line instead, install the separate `lingose-cli` package after
publication with `cargo install lingose-cli`; its executable is named `lingose`.
The [CLI guide](https://github.com/englishword/lingose-rust/blob/main/crates/lingose-cli/README.md)
describes local builds, word queries and text/file/stdin annotation.

## Migrate from 0.1.0

**Breaking change in 0.2.0:** `annotate_ips_with_skip_top` has been removed
without an alias. Use `annotate_ips_skip`; `annotate_ips(text)` still uses
a zero threshold. Replace the old call with:

```rust
fn main() -> lingose::Result<()> {
    let annotate: fn(&str, i64) -> lingose::Result<String> = lingose::annotate_ips_skip;
    assert_eq!(annotate("Abandon the book.", 5000)?, "Abandon the book.");
    Ok(())
}
```

The signature, returned ownership, validation, data and annotation behavior are
unchanged. Old source must be updated; the removed name fails to compile:

```rust,compile_fail
let _: fn(&str, i64) -> lingose::Result<String> = lingose::annotate_ips_with_skip_top;
```

All word queries, category lists and plain-text IPS annotation are implemented.
The default build (`meaning` and `categories` features enabled) embeds **50,335
word entries**, **24 categories** and a frequency index with **12,048 word keys**
(Top 5,000 continuous ranks).
With `default-features = false`, only the core pronunciation/morphology/root-lemma
lexicon and frequency index are embedded (omitting `meaning.bin` and
`categories.bin`). All required lexicon data is bundled; Cargo dependencies must
be available before an offline build.

Resources are validated and indexed lazily on first use, then shared across
calls and threads.

IPA is phonetic transcription; IPS marks pronunciation on the spelling; ISM
divides a word into morphemes; IPSM combines IPS with ISM. Learn more at
[lingose.com](https://lingose.com/). GitHub: [englishword/lingose-rust](https://github.com/englishword/lingose-rust).

## Query a word

```rust
use lingose::Result;

fn main() -> Result<()> {
    println!("{:?}", lingose::ipa("apple")?);
    println!("{:?}", lingose::ips("running")?);
    println!("{:?}", lingose::ism("running")?);
    println!("{:?}", lingose::ipsm("running")?);
    println!("{:?}", lingose::root_lemma("running")?);
    println!("{:?}", lingose::meaning("apple")?); // English by default
    println!("{:?}", lingose::meaning_with_lang("apple", "zh")?);
    println!("{}", lingose::kind("apple")?); // CET4 by default
    println!("{}", lingose::kind_with_label("apple", "IELTS")?);
    println!("{}", lingose::kind_list()?.len()); // Complete CET4 list
    println!("{}", lingose::kind_list_with_label("IELTS")?.len());
    println!("{:?}", lingose::labels()?);
    Ok(())
}
```

`IPA`, `IPS`, `ISM` and `IPSM` are re-exports of the corresponding lowercase
functions, with the same signatures and behavior. All functions return
`lingose::Result<T>`:

| Function | Successful result | Default or explicit option |
| --- | --- | --- |
| `ipa` / `IPA` | `Vec<String>` of selected, available IPA values | Word |
| `ips` / `IPS` | `Vec<String>` of selected, available IPS values | Word |
| `ism` / `ISM` | `Option<String>` containing the adopted morpheme division | Word |
| `ipsm` / `IPSM` | `Vec<String>` of selected IPSM values with valid dependencies | Word |
| `root_lemma` | `Option<String>` containing the saved word-family value | Word |
| `meaning` / `meaning_with_lang` | `Option<String>` containing the original meaning | `en`; explicit `en` or `zh` |
| `kind` / `kind_with_label` | `bool` category membership | `CET4`; explicit exact label |
| `kind_list` / `kind_list_with_label` | `Vec<String>` containing the complete ordered category list | `CET4`; explicit exact label |
| `labels` | `Vec<String>` of registered boolean category labels | Configuration order |
| `annotate_ips` / `annotate_ips_skip` | `String` containing the complete annotated text | `0`; explicit inclusive frequency threshold |

`root_lemma` returns saved data rather than running a new lemmatizer. Missing,
conflicting, unreviewed and invalid pronunciation candidates are excluded;
IPSM is returned only when its saved IPS/ISM dependencies remain valid.

Queries first use the exact word. Only when no such entry exists, the first
character is uppercase and every later character is not uppercase, they try
the lowercase form: `Apple` can fall back, while `US`, `iPhone` and `McDonald`
cannot. An existing entry with an unavailable field stops lookup. Saved values
are returned unchanged, without adjusting their case or deriving new forms.

`kind` and `kind_list` default to `CET4`; their `*_with_label` forms accept an
exact registered label such as `IELTS`. Labels are case-sensitive and are listed
by `labels()` in configuration order. `COLLINS` and `Band` are attributes, not
registered categories. `kind_list` returns every member's original word key in
saved root/rank/word business order, without generating case aliases. Invalid
labels return an error even for unknown words; registered empty lists succeed.

## Annotate plain text

```rust
fn main() -> lingose::Result<()> {
    let text = "Abandon the book. The apple and the hour.";
    println!("{}", lingose::annotate_ips(text)?); // skip_top = 0
    println!("{}", lingose::annotate_ips_skip(text, 1000)?);
    Ok(())
}
```

Rust expresses Python's default arguments through the default entry points,
`meaning_with_lang`, `kind_with_label`, `kind_list_with_label` and
`annotate_ips_skip`. `skip_top`
is an `i64`; negative values are rejected, and values above 5000 use 5000.
Frequency filtering keeps stored words, inflections and contractions with original
`NUMBER <= skip_top` unchanged, including equality and original numbering gaps.
Repeated words use their earliest number. Longer forms (if present in a custom
frequency image) take priority, and Unicode word boundaries keep adjacent unknown
text separate.
Filtering precedes unavailable-state checks and fallback; it does not invent
new skipped inflections.

Annotation preserves case, whitespace and punctuation. Only complete English
tokens are annotated; non-English spans, digits and mixed tokens such as `café`
or `apple123` pass through unchanged. Empty text or text without a complete
English token is returned unchanged without accessing either resource, for any
nonnegative threshold. Zero never loads frequency data. Positive thresholds check
the frequency resource followed by the lexicon, even when every token is skipped.
The API accepts plain text; HTML tags are treated as text rather than parsed as
a document.

`the` uses the next English token's first letter across whitespace and selected
quotes/brackets, stopping at punctuation or blank lines. Saved whole-word IPS
values take priority over contraction, hyphen, apostrophe and `s/es/ed/ing`
fallback. Blocked entries stop fallback; unknown parts use `[brackets]`.
Word-form fallback retains aligned stem marks and original suffix spelling;
ambiguous results remain bracketed. These text rules never update word queries.

## Results and errors

All calls are synchronous. Lists own their `Vec<String>` values, optional fields
own their `Option<String>` values, and annotation returns a `String`. Callers can
retain or modify results independently of the input and internal lexicon.

Valid unknown or unavailable results are `Ok(Vec::new())` for pronunciations,
`Ok(None)` for optional fields and `Ok(false)` for category membership. Present
empty strings, original Unicode and newlines are preserved. IPA, IPS and IPSM
lists are independent and must not be paired by index. `meaning` defaults to
English; `meaning_with_lang` accepts only exact `en` or `zh`. An exact entry with
false or unavailable membership blocks lowercase fallback.

Word arguments must be nonempty, contain no NUL and have no surrounding Python
whitespace; internal spaces and punctuation are allowed. Annotation accepts
empty text and surrounding whitespace, rejects NUL, and checks a negative
threshold before checking text. Word validation precedes language validation and
resource loading; category-label validation follows resource loading.

`Error` implements `std::error::Error` and `Display` and is non-exhaustive:

| Error variant | Meaning |
| --- | --- |
| `InvalidArgument { parameter, reason }` | A correctly typed argument has invalid contents. |
| `Data { resource, message }` | A required bundled resource failed validation. |
| `IncompatibleDataVersion { resource, expected, found }` | A bundled data version is unsupported or inconsistent. |

Callers matching errors must include a fallback arm. Error messages are
diagnostic text; the variant and parameter identify the failure. Resource errors
are propagated even for unknown words.

```rust
use lingose::{ipa, Error};

assert!(matches!(
    ipa(" apple"),
    Err(Error::InvalidArgument { parameter: "word", .. })
));
```

Rust rejects incorrect argument types at compile time:

```rust,compile_fail
lingose::ipa(123);
```

```rust,compile_fail
lingose::annotate_ips_skip("apple", true);
```

The full signatures, Python correspondence and validation order are recorded in
[the Rust interface contract](docs/rust-api.md).

## Development and validation

Edition **2024**, minimum Rust version **1.85**. The checked-in dependency
resolution has been tested with Rust/Cargo **1.85.0** and **1.93.1** on
`x86_64-pc-windows-msvc`. The resource loader
uses `sha2` 0.10.9 for integrity checks. The crate has no build script, database
driver or lexicon download step. Runtime requires no Python, Node, SQLite
installation, configuration or adjacent source checkout. Cargo may need the
network to acquire software dependencies before an offline build.

```sh
cargo check --offline --locked -p lingose --all-targets --all-features
cargo test --offline --locked -p lingose --all-features
```

Complete compilable examples are [query.rs](examples/query.rs) and
[annotate.rs](examples/annotate.rs). Run them with
`cargo run --offline --locked -p lingose --example query` and
`cargo run --offline --locked -p lingose --example annotate`.

CLI4.1 verified the 0.2.0 workspace with both toolchains above, including all
131 workspace Rust tests, six doctests and a full Python differential comparison
of 1,862,690 public results with zero differences. Release performance met the
fixed warmed-process budgets. A new executable path's first run still exceeded
the 300 ms startup budget; these measurements do not guarantee first-run latency.
This is Windows source-workspace evidence, separate from real 0.2.0 archives,
registry installation or other-platform execution. See the
[acceptance record](https://github.com/englishword/lingose-rust/blob/main/docs/cli-workspace-acceptance.md).

## License and credits

Project license: [CC BY 4.0](./LICENSE). Original Lingose data and notation by
**ZHAN Xianjue**, [lingose.com](https://lingose.com/). The original license,
author attribution and [source notices](SOURCES.md) are preserved. The source
notices distinguish software dependency licenses, Unicode-derived tables, the
bundled [Google Books Ngram CC BY 3.0 license](third_party/google-books-ngram/CC-BY-3.0.txt)
for `lingose-frequency`'s upstream corpus, and upstream data credits.
