//! Simple queries over the validated, shared lexicon.

use crate::{Result, data, validation};
use data::{Field, Lexicon};

pub(crate) fn list(word: &str, field: Field) -> Result<Vec<String>> {
    optional(word, field).map(|value| value.into_iter().collect())
}

pub(crate) fn optional(word: &str, field: Field) -> Result<Option<String>> {
    value_from(word, field, None, data::lexicon)
}

#[cfg(feature = "meaning")]
pub(crate) fn meaning(word: &str, lang: &str) -> Result<Option<String>> {
    let field = if lang == "zh" {
        Field::MeaningZh
    } else {
        Field::MeaningEn
    };
    value_from(word, field, Some(lang), data::lexicon)
}

// A loader argument lets isolated tests exercise the same validation/query path
// without replacing the process-wide resource cache or the bundled data.
pub(crate) fn value_from<'a>(
    word: &str,
    field: Field,
    lang: Option<&str>,
    load: impl FnOnce() -> Result<&'a Lexicon>,
) -> Result<Option<String>> {
    validation::word(word)?;
    #[cfg(any(feature = "meaning", test))]
    if let Some(lang) = lang {
        validation::language(lang)?;
    }
    #[cfg(not(any(feature = "meaning", test)))]
    let _ = lang;
    let lexicon = load()?;
    let index = lexicon.find(word);
    #[cfg(feature = "meaning")]
    if matches!(field, Field::MeaningEn | Field::MeaningZh) {
        return lexicon
            .meaning_field(index, matches!(field, Field::MeaningZh))
            .map(|value| value.map(str::to_owned));
    }
    Ok(index
        .and_then(|row| lexicon.image.field(row, field))
        .map(str::to_owned))
}
