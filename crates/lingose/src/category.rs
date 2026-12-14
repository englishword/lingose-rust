//! Category membership and stored business-order word lists.

use crate::{Error, Result, data, validation};
use data::{CategoryView, Lexicon};

pub(crate) fn kind(word: &str, label: &str) -> Result<bool> {
    kind_from(word, label, data::lexicon)
}

pub(crate) fn list(label: &str) -> Result<Vec<String>> {
    list_from(label, data::lexicon)
}

pub(crate) fn labels() -> Result<Vec<String>> {
    labels_from(data::lexicon)
}

fn ordinal(view: &CategoryView<'_>, label: &str) -> Result<usize> {
    (0..view.label_count())
        .find(|&index| view.label(index) == label)
        .ok_or(Error::InvalidArgument {
            parameter: "label",
            reason: "must be an exact registered category label",
        })
}

// Tests inject a local loader to verify precedence without replacing globals.
pub(crate) fn kind_from<'a>(
    word: &str,
    label: &str,
    load: impl FnOnce() -> Result<&'a Lexicon>,
) -> Result<bool> {
    validation::word(word)?;
    let lexicon = load()?;
    let view = lexicon.category_view()?;
    let ordinal = ordinal(&view, label)?;
    Ok(lexicon
        .find(word)
        .is_some_and(|index| view.kind(index, ordinal)))
}

pub(crate) fn list_from<'a>(
    label: &str,
    load: impl FnOnce() -> Result<&'a Lexicon>,
) -> Result<Vec<String>> {
    let lexicon = load()?;
    let view = lexicon.category_view()?;
    let ordinal = ordinal(&view, label)?;
    Ok(view.members(ordinal))
}

pub(crate) fn labels_from<'a>(load: impl FnOnce() -> Result<&'a Lexicon>) -> Result<Vec<String>> {
    let lexicon = load()?;
    let view = lexicon.category_view()?;
    Ok((0..view.label_count())
        .map(|index| view.label(index).to_owned())
        .collect())
}
