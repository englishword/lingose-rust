# Data sources and attribution

Original Lingose data and notation by **ZHAN Xianjue**, [lingose.com](https://lingose.com/), licensed under [CC BY 4.0](LICENSE).

## Sources

| Data | Source |
| --- | --- |
| `IPA` | Generated using [Phonemizer](https://github.com/bootphon/phonemizer) and [eSpeak NG](https://github.com/espeak-ng/espeak-ng). |
| `IPS`, `ISM`, `rank`, `root_lemma` | Original Lingose data. |
| `IPSM` | Derived from IPS and ISM using Lingose notation. |
| `kind` | Primarily original Lingose data; some labels were rebuilt with reference to external vocabulary lists. |
| `meaning_en` | Adapted from [ECDICT](https://github.com/skywind3000/ECDICT) with extensive rewriting. |
| `meaning_zh` | Translated from the English meanings. |
| Frequency data | [Lingose English Frequency List](https://github.com/englishword/lingose-frequency) (`lingose-frequency`, Top 5,000), derived from the [Google Books Ngram Dataset v3](https://books.google.com/ngrams/info) (`20200217`, English `2010–2019` 1-grams) via [`orgtre/google-books-ngram-frequency`](https://github.com/orgtre/google-books-ngram-frequency). |

Verified local tool versions: **Phonemizer 3.3.0**, **eSpeak NG 1.52.0**.

## Upstream credits

- **Phonemizer:** Mathieu Bernard and Hadrien Titeux, [JOSS 6(68), 3958 (2021)](https://doi.org/10.21105/joss.03958). [Software license](https://github.com/bootphon/phonemizer#licence).
- **eSpeak NG:** the eSpeak NG contributors, based on Jonathan Duddington's eSpeak. [Software license](https://github.com/espeak-ng/espeak-ng/blob/master/COPYING).
- **ECDICT:** Copyright (c) 2025 Linwei. [MIT license](https://github.com/skywind3000/ECDICT/blob/master/LICENSE).
- **Google Books Ngram Dataset (Version 3 / `20200217`, English `2010–2019` 1-grams) via `orgtre/google-books-ngram-frequency`:** Underlying corpus by Google LLC ([info](https://books.google.com/ngrams/info), [datasets index](https://storage.googleapis.com/books/ngrams/books/datasetsv3.html)), pre-aggregated by [`orgtre/google-books-ngram-frequency`](https://github.com/orgtre/google-books-ngram-frequency) (commit `e20471c15a758be3362b16d07870b34df4f7ccc3`), licensed under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) ([bundled legal code](crates/lingose/third_party/google-books-ngram/CC-BY-3.0.txt)). Changes made in [`lingose-frequency`](https://github.com/englishword/lingose-frequency): merged cleaned 1-gram and POS counts, filtered OCR/noise tokens, grouped inflections under canonical ASCII lemmas with standard English capitalization, completed regular paradigms, and exported Top 5,000 continuous ranks as RFC 4180 CSV. Neither Google nor `orgtre` is affiliated with, sponsors, or endorses Lingose or its derivative frequency list.

Third-party works retain their own licenses.
