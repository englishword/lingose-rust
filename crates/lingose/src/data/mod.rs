//! Independent lazy resources with borrowed, immutable query indices.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::{Result, data_meta as meta};

#[cfg(feature = "categories")]
use image::CategoriesImage;
#[cfg(any(feature = "meaning", feature = "categories"))]
use image::CompanionExpected;
#[cfg(feature = "meaning")]
use image::MeaningImage;
use image::{Counts, Expected, Image, Kind, corrupt};

mod image;

pub(crate) use image::{AnnotationState, Field};

static LEXICON_BYTES: &[u8] = include_bytes!("../../data/lexicon.bin");
#[cfg(feature = "meaning")]
static MEANING_BYTES: &[u8] = include_bytes!("../../data/meaning.bin");
#[cfg(feature = "categories")]
static CATEGORIES_BYTES: &[u8] = include_bytes!("../../data/categories.bin");
static FREQUENCY_BYTES: &[u8] = include_bytes!("../../data/frequency.bin");

const LEXICON_EXPECTED: Expected<'static> = Expected {
    resource: "lexicon",
    kind: Kind::Lexicon,
    sha256: meta::LEXICON_SHA256,
    bytes: meta::LEXICON_BYTES,
    counts: Counts {
        strings: meta::LEXICON_STRINGS,
        entries: meta::LEXICON_ENTRIES,
        labels: meta::LEXICON_LABELS,
        members: meta::LEXICON_MEMBERS,
        frequency_words: meta::LEXICON_FREQUENCY_WORDS,
        pool_bytes: meta::LEXICON_POOL_BYTES,
    },
};
#[cfg(feature = "meaning")]
const MEANING_EXPECTED: CompanionExpected<'static> = CompanionExpected {
    resource: "meaning",
    magic: b"LNGMNG01",
    sha256: meta::MEANING_SHA256,
    bytes: meta::MEANING_BYTES,
    counts: Counts {
        strings: meta::MEANING_STRINGS,
        entries: meta::MEANING_ENTRIES,
        labels: 0,
        members: 0,
        frequency_words: 0,
        pool_bytes: meta::MEANING_POOL_BYTES,
    },
};
#[cfg(feature = "categories")]
const CATEGORIES_EXPECTED: CompanionExpected<'static> = CompanionExpected {
    resource: "categories",
    magic: b"LNGCAT01",
    sha256: meta::CATEGORIES_SHA256,
    bytes: meta::CATEGORIES_BYTES,
    counts: Counts {
        strings: meta::CATEGORIES_STRINGS,
        entries: meta::CATEGORIES_ENTRIES,
        labels: meta::CATEGORIES_LABELS,
        members: meta::CATEGORIES_MEMBERS,
        frequency_words: 0,
        pool_bytes: meta::CATEGORIES_POOL_BYTES,
    },
};
const FREQUENCY_EXPECTED: Expected<'static> = Expected {
    resource: "frequency",
    kind: Kind::Frequency,
    sha256: meta::FREQUENCY_SHA256,
    bytes: meta::FREQUENCY_BYTES,
    counts: Counts {
        strings: meta::FREQUENCY_STRINGS,
        entries: meta::FREQUENCY_ENTRIES,
        labels: meta::FREQUENCY_LABELS,
        members: meta::FREQUENCY_MEMBERS,
        frequency_words: meta::FREQUENCY_FREQUENCY_WORDS,
        pool_bytes: meta::FREQUENCY_POOL_BYTES,
    },
};

#[cfg(feature = "categories")]
pub(crate) enum CategoryView<'a> {
    Split(&'a Image<'static>, &'a CategoriesImage<'static>),
    #[cfg(test)]
    Inline(&'a Image<'static>),
}

#[cfg(feature = "categories")]
impl<'a> CategoryView<'a> {
    pub(crate) fn label_count(&self) -> usize {
        match self {
            Self::Split(_, categories) => categories.counts().labels,
            #[cfg(test)]
            Self::Inline(image) => image.counts().labels,
        }
    }

    pub(crate) fn label(&self, ordinal: usize) -> &'a str {
        match self {
            Self::Split(_, categories) => categories.label(ordinal),
            #[cfg(test)]
            Self::Inline(image) => image.label(ordinal),
        }
    }

    pub(crate) fn kind(&self, index: usize, ordinal: usize) -> bool {
        match self {
            Self::Split(_, categories) => categories.kind(index, ordinal),
            #[cfg(test)]
            Self::Inline(image) => image.kind(index, ordinal),
        }
    }

    pub(crate) fn members(&self, ordinal: usize) -> Vec<String> {
        match self {
            Self::Split(image, categories) => categories
                .member_indices(ordinal)
                .map(|index| image.word(index).to_owned())
                .collect(),
            #[cfg(test)]
            Self::Inline(image) => image.members(ordinal).map(str::to_owned).collect(),
        }
    }
}

pub(crate) struct Lexicon {
    pub(crate) image: Image<'static>,
    words: HashMap<&'static str, usize>,
    #[cfg(feature = "meaning")]
    meaning_bytes: Option<&'static [u8]>,
    #[cfg(feature = "meaning")]
    meaning: OnceLock<Result<MeaningImage<'static>>>,
    #[cfg(feature = "categories")]
    categories_bytes: Option<&'static [u8]>,
    #[cfg(feature = "categories")]
    categories: OnceLock<Result<CategoriesImage<'static>>>,
    #[cfg(all(test, feature = "meaning"))]
    meaning_attempts: std::sync::atomic::AtomicUsize,
    #[cfg(all(test, feature = "categories"))]
    categories_attempts: std::sync::atomic::AtomicUsize,
}

impl Lexicon {
    fn load(
        bytes: &'static [u8],
        #[cfg(feature = "meaning")] meaning_bytes: Option<&'static [u8]>,
        #[cfg(feature = "categories")] categories_bytes: Option<&'static [u8]>,
    ) -> Result<Self> {
        let image = Image::parse(bytes, LEXICON_EXPECTED)?;
        let mut words = HashMap::new();
        words
            .try_reserve(image.counts().entries)
            .map_err(|_| corrupt("lexicon", "cannot allocate exact word index"))?;
        for index in 0..image.counts().entries {
            words.insert(image.word(index), index);
        }
        Ok(Self {
            image,
            words,
            #[cfg(feature = "meaning")]
            meaning_bytes,
            #[cfg(feature = "meaning")]
            meaning: OnceLock::new(),
            #[cfg(feature = "categories")]
            categories_bytes,
            #[cfg(feature = "categories")]
            categories: OnceLock::new(),
            #[cfg(all(test, feature = "meaning"))]
            meaning_attempts: std::sync::atomic::AtomicUsize::new(0),
            #[cfg(all(test, feature = "categories"))]
            categories_attempts: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    #[cfg(test)]
    pub(crate) fn from_inline(image: Image<'static>, words: HashMap<&'static str, usize>) -> Self {
        Self {
            image,
            words,
            #[cfg(feature = "meaning")]
            meaning_bytes: None,
            #[cfg(feature = "meaning")]
            meaning: OnceLock::new(),
            #[cfg(feature = "categories")]
            categories_bytes: None,
            #[cfg(feature = "categories")]
            categories: OnceLock::new(),
            #[cfg(all(test, feature = "meaning"))]
            meaning_attempts: std::sync::atomic::AtomicUsize::new(0),
            #[cfg(all(test, feature = "categories"))]
            categories_attempts: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub(crate) fn find_exact(&self, word: &str) -> Option<usize> {
        self.words.get(word).copied()
    }

    // An exact entry stops lookup even when its requested field is unavailable.
    // Annotation uses a different fallback policy and must not call this helper.
    pub(crate) fn find(&self, word: &str) -> Option<usize> {
        self.find_exact(word).or_else(|| {
            crate::query_case::lower_variant(word).and_then(|lower| self.find_exact(&lower))
        })
    }

    #[cfg(feature = "meaning")]
    pub(crate) fn meaning(&self) -> Result<Option<&MeaningImage<'static>>> {
        let Some(bytes) = self.meaning_bytes else {
            return Ok(None);
        };
        let image = cached(&self.meaning, || {
            #[cfg(test)]
            self.meaning_attempts
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let parsed = MeaningImage::parse(bytes, MEANING_EXPECTED)?;
            if parsed.counts().entries != self.image.counts().entries {
                return Err(corrupt(
                    "meaning",
                    "meaning entry count disagrees with core lexicon",
                ));
            }
            Ok(parsed)
        })?;
        Ok(Some(image))
    }

    #[cfg(feature = "meaning")]
    pub(crate) fn meaning_field(
        &self,
        index: Option<usize>,
        is_zh: bool,
    ) -> Result<Option<&'static str>> {
        // Load companion meaning resource even when the word is unknown so a
        // corrupt or incompatible table is never masked as Ok(None).
        if let Some(meaning) = self.meaning()? {
            return Ok(index.and_then(|row| meaning.field(row, is_zh)));
        }
        let field = if is_zh {
            Field::MeaningZh
        } else {
            Field::MeaningEn
        };
        Ok(index.and_then(|row| self.image.field(row, field)))
    }

    #[cfg(feature = "categories")]
    pub(crate) fn categories(&self) -> Result<Option<&CategoriesImage<'static>>> {
        let Some(bytes) = self.categories_bytes else {
            return Ok(None);
        };
        let image = cached(&self.categories, || {
            #[cfg(test)]
            self.categories_attempts
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let parsed = CategoriesImage::parse(bytes, CATEGORIES_EXPECTED)?;
            if parsed.counts().entries != self.image.counts().entries {
                return Err(corrupt(
                    "categories",
                    "category entry count disagrees with core lexicon",
                ));
            }
            Ok(parsed)
        })?;
        Ok(Some(image))
    }

    #[cfg(feature = "categories")]
    pub(crate) fn category_view(&self) -> Result<CategoryView<'_>> {
        if let Some(categories) = self.categories()? {
            return Ok(CategoryView::Split(&self.image, categories));
        }
        #[cfg(test)]
        {
            Ok(CategoryView::Inline(&self.image))
        }
        #[cfg(not(test))]
        {
            unreachable!("production lexicon always carries categories bytes when enabled")
        }
    }
}

pub(crate) struct Frequency {
    pub(crate) image: Image<'static>,
    pub(crate) special: Vec<(&'static str, u32)>,
}

impl Frequency {
    fn load(bytes: &'static [u8]) -> Result<Self> {
        Self::from_image(Image::parse(bytes, FREQUENCY_EXPECTED)?)
    }

    fn from_image(image: Image<'static>) -> Result<Self> {
        let mut special = Vec::new();
        for index in 0..image.counts().frequency_words {
            let (word, number) = image.frequency(index);
            // Pinned v1 frequency keys are all lowercase ASCII. The literal
            // IGNORECASE matcher relies on this explicit, checked domain.
            if !word.is_ascii() {
                return Err(corrupt(
                    "frequency",
                    "v1 matching requires ASCII frequency keys",
                ));
            }
            if !crate::annotation::is_english(word) {
                special.push((word, number));
            }
        }
        special.sort_unstable_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(b.0)));
        Ok(Self { image, special })
    }

    pub(crate) fn contains(&self, word: &str, skip_top: u32) -> bool {
        self.image
            .find_frequency(word)
            .is_some_and(|number| number <= skip_top.min(meta::MAX_SKIP_TOP))
    }
}

pub(crate) struct AnnotationResources<'a> {
    pub(crate) lexicon: &'a Lexicon,
    pub(crate) frequency: Option<&'a Frequency>,
}

struct Resources {
    lexicon_bytes: &'static [u8],
    #[cfg(feature = "meaning")]
    meaning_bytes: Option<&'static [u8]>,
    #[cfg(feature = "categories")]
    categories_bytes: Option<&'static [u8]>,
    frequency_bytes: &'static [u8],
    lexicon: OnceLock<Result<Lexicon>>,
    frequency: OnceLock<Result<Frequency>>,
    #[cfg(test)]
    lexicon_attempts: std::sync::atomic::AtomicUsize,
    #[cfg(test)]
    frequency_attempts: std::sync::atomic::AtomicUsize,
}

impl Resources {
    const fn new(lexicon_bytes: &'static [u8], frequency_bytes: &'static [u8]) -> Self {
        Self {
            lexicon_bytes,
            #[cfg(feature = "meaning")]
            meaning_bytes: Some(MEANING_BYTES),
            #[cfg(feature = "categories")]
            categories_bytes: Some(CATEGORIES_BYTES),
            frequency_bytes,
            lexicon: OnceLock::new(),
            frequency: OnceLock::new(),
            #[cfg(test)]
            lexicon_attempts: std::sync::atomic::AtomicUsize::new(0),
            #[cfg(test)]
            frequency_attempts: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    #[cfg(all(test, any(feature = "meaning", feature = "categories")))]
    const fn with_companions(
        lexicon_bytes: &'static [u8],
        #[cfg(feature = "meaning")] meaning_bytes: Option<&'static [u8]>,
        #[cfg(feature = "categories")] categories_bytes: Option<&'static [u8]>,
        frequency_bytes: &'static [u8],
    ) -> Self {
        Self {
            lexicon_bytes,
            #[cfg(feature = "meaning")]
            meaning_bytes,
            #[cfg(feature = "categories")]
            categories_bytes,
            frequency_bytes,
            lexicon: OnceLock::new(),
            frequency: OnceLock::new(),
            lexicon_attempts: std::sync::atomic::AtomicUsize::new(0),
            frequency_attempts: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    fn lexicon(&self) -> Result<&Lexicon> {
        cached(&self.lexicon, || {
            #[cfg(test)]
            self.lexicon_attempts
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Lexicon::load(
                self.lexicon_bytes,
                #[cfg(feature = "meaning")]
                self.meaning_bytes,
                #[cfg(feature = "categories")]
                self.categories_bytes,
            )
        })
    }

    fn frequency(&self) -> Result<&Frequency> {
        cached(&self.frequency, || {
            #[cfg(test)]
            self.frequency_attempts
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Frequency::load(self.frequency_bytes)
        })
    }

    // P3 supplies whether its tokenizer found a convertible English token.
    // Policy is centralized here without approximating tokenization in P2.2.
    fn for_annotation(
        &self,
        has_tokens: bool,
        skip_top: u32,
    ) -> Result<Option<AnnotationResources<'_>>> {
        if !has_tokens {
            return Ok(None);
        }
        let frequency = if skip_top == 0 {
            None
        } else {
            Some(self.frequency()?)
        };
        let lexicon = self.lexicon()?;
        Ok(Some(AnnotationResources { lexicon, frequency }))
    }
}

fn cached<T>(cell: &OnceLock<Result<T>>, initialize: impl FnOnce() -> Result<T>) -> Result<&T> {
    cell.get_or_init(initialize).as_ref().map_err(Clone::clone)
}

static RESOURCES: Resources = Resources::new(LEXICON_BYTES, FREQUENCY_BYTES);

pub(crate) fn lexicon() -> Result<&'static Lexicon> {
    RESOURCES.lexicon()
}

pub(crate) fn for_annotation(
    has_tokens: bool,
    skip_top: u32,
) -> Result<Option<AnnotationResources<'static>>> {
    RESOURCES.for_annotation(has_tokens, skip_top)
}

#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod p41_joint_error_tests;
#[cfg(test)]
mod tests;
