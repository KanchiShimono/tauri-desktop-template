use std::str::FromStr;

use domain::assignee::AssigneeName;
use icu_casemap::CaseMapper;
use icu_normalizer::ComposingNormalizer;
use icu_normalizer::DecomposingNormalizer;
use icu_normalizer::properties::CanonicalCombiningClassMap;
use icu_properties::CodePointMapData;
use icu_properties::CodePointSetData;
use icu_properties::props::CanonicalCombiningClass;
use icu_properties::props::GeneralCategory;
use icu_properties::props::GeneralCategoryGroup;
use icu_properties::props::Script;
use icu_properties::props::WhiteSpace;
use icu_properties::script::ScriptWithExtensions;
use thiserror::Error;

/// A locale-independent key for literal substring searches on assignee names.
/// Changes to the resulting keys require a migration that clears them for backfill.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NameSearchKey(String);

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("search text must contain a non-whitespace character")]
pub struct BlankSearch;

impl From<&AssigneeName> for NameSearchKey {
    fn from(name: &AssigneeName) -> Self {
        Self(normalize_name(name.as_ref()))
    }
}

impl FromStr for NameSearchKey {
    type Err = BlankSearch;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let key = normalize_name(text);
        if key.is_empty() {
            Err(BlankSearch)
        } else {
            Ok(Self(key))
        }
    }
}

impl AsRef<str> for NameSearchKey {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

fn normalize_name(text: &str) -> String {
    let chars = text.chars().map(|ch| match ch {
        '゛' => '\u{3099}',
        '゜' => '\u{309a}',
        _ => ch,
    });
    let decomposed: String = DecomposingNormalizer::new_nfkd()
        .normalize_iter(chars)
        .collect();
    let folded = CaseMapper::new().fold_string(&decomposed);
    let categories = CodePointMapData::<GeneralCategory>::new();
    let filtered = DecomposingNormalizer::new_nfd()
        .normalize_iter(folded.chars())
        .map(fold_name_char)
        .scan(Script::Unknown, |base, ch| {
            let retained = if GeneralCategoryGroup::Mark.contains(categories.get(ch)) {
                (!skip_mark(*base, ch)).then_some(ch)
            } else {
                *base = ScriptWithExtensions::new().get_script_val(ch);
                Some(ch)
            };
            // An omitted mark must not end the scan.
            Some(retained)
        })
        .flatten();
    let composed: String = ComposingNormalizer::new_nfc()
        .normalize_iter(filtered)
        .collect();

    let whitespace = CodePointSetData::new::<WhiteSpace>();
    composed
        .split(|ch| whitespace.contains(ch))
        .filter(|part| !part.is_empty())
        .fold(String::new(), join_name_part)
}

fn fold_name_char(ch: char) -> char {
    match ch {
        'ァ'..='ヶ' | 'ヽ'..='ヾ' => char::from_u32(u32::from(ch) - 0x60).unwrap_or(ch),
        '’' => '\'',
        '‐' => '-',
        _ => ch,
    }
}

fn skip_mark(base: Script, mark: char) -> bool {
    match base {
        Script::Latin => {
            CanonicalCombiningClassMap::new().get(mark) != CanonicalCombiningClass::NotReordered
                && ScriptWithExtensions::new()
                    .get_script_extensions_val(mark)
                    .iter()
                    .any(|script| {
                        matches!(script, Script::Latin | Script::Common | Script::Inherited)
                    })
        }
        Script::Hiragana | Script::Katakana => matches!(mark, '\u{3099}' | '\u{309a}'),
        Script::Han => matches!(mark, '\u{fe00}'..='\u{fe02}' | '\u{e0100}'..='\u{e01ef}'),
        _ => false,
    }
}

fn is_japanese_letter(ch: char) -> bool {
    matches!(
        ScriptWithExtensions::new().get_script_val(ch),
        Script::Han | Script::Hiragana | Script::Katakana
    ) || ch == 'ー'
}

fn join_name_part(key: String, part: &str) -> String {
    let adjacent_japanese =
        key.ends_with(is_japanese_letter) && part.starts_with(is_japanese_letter);
    if key.is_empty() || adjacent_japanese {
        key + part
    } else {
        key + " " + part
    }
}

#[cfg(test)]
#[path = "name_search_tests.rs"]
mod tests;
