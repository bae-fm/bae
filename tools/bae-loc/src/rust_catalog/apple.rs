use std::collections::{btree_map::Entry, BTreeMap};
use std::fmt;
use std::path::Path;

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use super::{locales, nonempty, Argument, Atom, CompiledMessage, Location, Part, Table};
use crate::mf1::PluralCategory;
use crate::{SOURCE_LOCALE, TARGET_LOCALES};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Catalog {
    source_language: String,
    version: String,
    strings: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Message {
    localizations: BTreeMap<String, Value>,
    #[serde(rename = "comment")]
    _comment: Option<String>,
    #[serde(rename = "extractionState")]
    _extraction_state: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StringUnit {
    string_unit: Translation,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Translation {
    state: String,
    value: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Variations {
    plural: BTreeMap<String, Value>,
}

/// serde_json's Value accepts repeated object keys. Read an object with unique
/// keys at each level so a second translation cannot replace the first.
struct UniqueValue(Value);

impl<'de> Deserialize<'de> for UniqueValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct UniqueVisitor;

        impl<'de> Visitor<'de> for UniqueVisitor {
            type Value = UniqueValue;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object or a string")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(UniqueValue(Value::String(value.to_string())))
            }

            fn visit_map<M: MapAccess<'de>>(self, mut entries: M) -> Result<Self::Value, M::Error> {
                let mut object = Map::new();
                while let Some(key) = entries.next_key::<String>()? {
                    if object.contains_key(&key) {
                        return Err(de::Error::custom(format!("duplicate key {key:?}")));
                    }
                    let UniqueValue(value) = entries
                        .next_value()
                        .map_err(|error| de::Error::custom(format!("{key:?}: {error}")))?;
                    object.insert(key, value);
                }
                Ok(UniqueValue(Value::Object(object)))
            }
        }

        deserializer.deserialize_any(UniqueVisitor)
    }
}

pub(super) fn read(path: &Path, table: &str, source: &str) -> Result<Table, String> {
    let source_error = |error| format!("{} [{table}]: {error}", path.display());
    let UniqueValue(json) = serde_json::from_str(source).map_err(source_error)?;
    let catalog: Catalog = serde_json::from_value(json).map_err(source_error)?;
    if catalog.source_language != SOURCE_LOCALE || catalog.version != "1.0" {
        return Err(format!(
            "{} [{table}]: expected source language {SOURCE_LOCALE} and version 1.0, found {:?} and {:?}",
            path.display(), catalog.source_language, catalog.version
        ));
    }

    catalog
        .strings
        .into_iter()
        .map(|(key, raw)| {
            let location = Location { path, table, key: &key, locale: SOURCE_LOCALE };
            let message = read_message(location, raw)?;
            Ok((key, message))
        })
        .collect()
}

fn read_message(source: Location<'_>, raw: Value) -> Result<CompiledMessage, String> {
    let Message { mut localizations, .. } = source.check(decode(raw))?;
    for locale in localizations.keys() {
        if locale != SOURCE_LOCALE && !TARGET_LOCALES.contains(&locale.as_str()) {
            return Location { locale, ..source }.check(Err("locale does not ship".to_string()));
        }
    }
    let english = match localizations.remove(SOURCE_LOCALE) {
        Some(raw) => source.check(read_form(raw))?,
        None => Form::Flat(source.check(tokenize(source.key))?),
    };
    let signature = english.signature();
    let arguments: Vec<_> = signature.values().copied().collect();
    if signature.keys().copied().ne(0..arguments.len()) {
        return source.check(Err(format!(
            "English slots must be contiguous from 1, found {}",
            slots(signature)
        )));
    }

    let mut forms = vec![source.check(english.compile(&arguments))?];
    for locale in locales().skip(1) {
        let location = Location { locale, ..source };
        let raw = location.check(
            localizations.remove(locale).ok_or_else(|| "translation is missing".to_string()),
        )?;
        let form = location.check(read_form(raw))?;
        forms.push(location.check(form.compile(&arguments))?);
    }
    Ok(CompiledMessage { arguments, bridge_order: None, forms })
}

fn decode<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|error| error.to_string())
}

enum Form {
    Flat(Template),
    Plural { other: Template, cases: Vec<(PluralCategory, Template)> },
}

impl Form {
    fn signature(&self) -> &BTreeMap<usize, Argument> {
        match self {
            Self::Flat(template) | Self::Plural { other: template, .. } => &template.slots,
        }
    }

    fn compile(self, arguments: &[Argument]) -> Result<Vec<Part>, String> {
        match self {
            Self::Flat(template) => {
                template.check_slots(arguments, false)?;
                Ok(template.atoms.into_iter().map(Part::Flat).collect())
            }
            Self::Plural { other, cases } => {
                if !matches!(arguments, [Argument::Signed | Argument::Unsigned]) {
                    return Err(
                        "a whole-message plural requires one integer slot in English".to_string()
                    );
                }
                let cases = cases
                    .into_iter()
                    .chain([(PluralCategory::Other, other)])
                    .map(|(category, template)| {
                        template
                            .check_slots(arguments, true)
                            .map_err(|error| format!("{}: {error}", category.as_cldr()))?;
                        Ok((category, template.atoms))
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                Ok(vec![Part::Plural { slot: 0, cases }])
            }
        }
    }
}

fn read_form(raw: Value) -> Result<Form, String> {
    let Value::Object(mut shape) = raw else {
        return Err("expected a string unit or plural variations".to_string());
    };
    if shape.len() == 1 {
        if let Some(variations) = shape.remove("variations") {
            let Variations { mut plural } = decode(variations)?;
            let other = plural.remove("other").ok_or("plural is missing its other form")?;
            let other = read_unit(other).map_err(|error| format!("other: {error}"))?;
            let cases = plural
                .into_iter()
                .map(|(form, unit)| {
                    let category = PluralCategory::from_keyword(&form)
                        .ok_or_else(|| format!("unknown plural category {form:?}"))?;
                    let template = read_unit(unit).map_err(|error| format!("{form}: {error}"))?;
                    Ok((category, template))
                })
                .collect::<Result<Vec<_>, String>>()?;
            return Ok(Form::Plural { other, cases });
        }
        if shape.contains_key("stringUnit") {
            return Ok(Form::Flat(read_unit(Value::Object(shape))?));
        }
    }
    Err(format!("unsupported localization fields {:?}", shape.keys().collect::<Vec<_>>()))
}

fn read_unit(raw: Value) -> Result<Template, String> {
    let StringUnit { string_unit: translation } = decode(raw)?;
    if translation.state != "translated" {
        return Err(format!("expected translated state, found {:?}", translation.state));
    }
    tokenize(&translation.value)
}

struct Template {
    atoms: Vec<Atom>,
    slots: BTreeMap<usize, Argument>,
}

impl Template {
    fn check_slots(&self, expected: &[Argument], can_omit_count: bool) -> Result<(), String> {
        if can_omit_count && self.slots.is_empty() {
            return Ok(());
        }
        if self
            .slots
            .iter()
            .map(|(&slot, &kind)| (slot, kind))
            .ne(expected.iter().copied().enumerate())
        {
            return Err(format!(
                "expected slot types {expected:?}, found slots {}",
                slots(&self.slots)
            ));
        }
        Ok(())
    }
}

fn slots(slots: &BTreeMap<usize, Argument>) -> String {
    slots
        .iter()
        .map(|(slot, kind)| format!("{}: {kind:?}", slot + 1))
        .collect::<Vec<_>>()
        .join(", ")
}

fn tokenize(value: &str) -> Result<Template, String> {
    nonempty(value)?;
    let mut atoms = Vec::new();
    let mut slots = BTreeMap::new();
    let mut text = String::new();
    let mut positional = None;
    let mut unparsed = value;
    while let Some((literal, specifier)) = unparsed.split_once('%') {
        text.push_str(literal);
        if let Some(after) = specifier.strip_prefix('%') {
            text.push('%');
            unparsed = after;
            continue;
        }

        let (slot, argument, after) = parse_specifier(specifier)?;
        let has_position = slot.is_some();
        if positional.is_some_and(|previous| previous != has_position) {
            return Err("message mixes positional and sequential specifiers".to_string());
        }
        positional = Some(has_position);
        let slot = slot.unwrap_or(slots.len());
        match slots.entry(slot) {
            Entry::Occupied(old) if *old.get() != argument => {
                return Err(format!("slot {} has conflicting types", slot + 1));
            }
            Entry::Occupied(_) => {}
            Entry::Vacant(entry) => {
                entry.insert(argument);
            }
        }
        if !text.is_empty() {
            atoms.push(Atom::Text(std::mem::take(&mut text)));
        }
        atoms.push(Atom::Slot(slot));
        unparsed = after;
    }
    text.push_str(unparsed);
    if !text.is_empty() {
        atoms.push(Atom::Text(text));
    }
    Ok(Template { atoms, slots })
}

fn parse_specifier(text: &str) -> Result<(Option<usize>, Argument, &str), String> {
    let digits = text.trim_start_matches(|ch: char| ch.is_ascii_digit());
    let (slot, suffix) = if digits.len() == text.len() {
        (None, text)
    } else {
        let position = &text[..text.len() - digits.len()];
        let suffix = digits.strip_prefix('$').ok_or("expected '$' after the slot number")?;
        if position.starts_with('0') {
            return Err("positional slots start at 1 and cannot have leading zeros".to_string());
        }
        let number = position
            .parse::<usize>()
            .map_err(|error| format!("invalid slot {position:?}: {error}"))?;
        (Some(number - 1), suffix)
    };
    for (specifier, kind) in
        [("@", Argument::Text), ("lld", Argument::Signed), ("llu", Argument::Unsigned)]
    {
        if let Some(after) = suffix.strip_prefix(specifier) {
            return Ok((slot, kind, after));
        }
    }
    Err(format!("unsupported format specifier after '%' in {text:?}"))
}
