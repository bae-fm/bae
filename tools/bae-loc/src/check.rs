//! Catalog validation, run by `loc-gen check`, on two axes.
//!
//! `validate` guards each message against the mistakes that would otherwise
//! surface as a wrong or missing string at runtime: an undeclared placeholder, a
//! declared argument the message never uses, a plural over a non-integer, a
//! malformed MF1 value, an id outside the `core.`/`ui.` namespaces, a source
//! or translation that ends a sentence twice ("。。") or writes an ellipsis as
//! three full stops ("..." for "…") or an apostrophe as a straight quote
//! mark, an English source that breaks a
//! sentence with a dash, or a plural whose message never shows the number.
//!
//! `locale_coverage` holds the catalog to `TARGET_LOCALES`. A message missing a
//! target locale emits the English source under that locale (see
//! `emit::localized`), so the app ships English while claiming to be
//! translated; a message carrying a locale outside the set emits nothing and the
//! translation is dead weight. Both are silent at runtime, which is why they are
//! a build failure here.
//!
//! The cross-check between catalog ids and the Rust message enums is the
//! `loc_key_coverage` test module in `bae-bridge/src/types.rs`; this module is
//! the catalog-only half.

use std::collections::BTreeMap;

use crate::mf1::{self, Node};
use crate::{validate_namespace, ArgType, Catalog, Message, SOURCE_LOCALE, TARGET_LOCALES};

/// Validate every message. Returns all problems found (not just the first) so a
/// catalog edit gets the full list in one pass.
pub fn validate(cat: &Catalog) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    for (id, msg) in &cat.messages {
        if let Err(e) = validate_namespace(id) {
            errs.push(e);
        }
        let nodes = match mf1::parse(&msg.value) {
            Ok(n) => n,
            Err(e) => {
                errs.push(format!("{id}: {e}"));
                continue;
            }
        };
        if let Err(problems) = argument_order(&nodes, &msg.args) {
            errs.extend(problems.into_iter().map(|problem| format!("{id}: {problem}")));
        }
        errs.extend(punctuation_errors(id, msg));
        if let Err(e) = plural_shows_number(&nodes) {
            errs.push(format!("{id} [{SOURCE_LOCALE}]: {e}"));
        }
        for (locale, translation) in &msg.translations {
            if let Err(e) = mf1::parse(translation).and_then(|nodes| plural_shows_number(&nodes)) {
                errs.push(format!("{id} [{locale}]: {e}"));
            }
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

/// Check a parsed message against its declaration and return its referenced
/// arguments in first-mention order.
pub(crate) fn argument_order(
    nodes: &[Node],
    declared: &BTreeMap<String, ArgType>,
) -> Result<Vec<String>, Vec<String>> {
    let referenced = mf1::referenced_args(nodes);
    let mut errors = Vec::new();
    for arg in &referenced {
        if !declared.contains_key(arg) {
            errors.push(format!("`{{{arg}}}` is used but not declared in `args`"));
        }
    }
    for arg in declared.keys() {
        if !referenced.contains(arg) {
            errors.push(format!("declared argument `{arg}` is never used"));
        }
    }
    for node in nodes {
        if let Node::Plural { arg, .. } = node {
            if declared.get(arg) != Some(&ArgType::Int) {
                errors.push(format!("plural argument `{arg}` must be `Int`"));
            }
        }
    }
    if errors.is_empty() {
        Ok(referenced)
    } else {
        Err(errors)
    }
}

/// Refuse a plural whose message never shows the number: no variant has `#` or
/// the argument's name, and the text around the plural doesn't name it either.
/// Apple's string compiler fails when a whole English message is such a plural,
/// and text that differs by a count without showing it is two messages.
pub(crate) fn plural_shows_number(nodes: &[Node]) -> Result<(), String> {
    for node in nodes {
        let Node::Plural { arg, cases } = node else { continue };
        let names_it = |part: &Node| matches!(part, Node::Arg(name) if name == arg);
        let mut in_variants = cases.iter().flat_map(|case| &case.message);
        let shown = nodes.iter().any(names_it)
            || in_variants.any(|part| *part == Node::Pound || names_it(part));
        if !shown {
            return Err(format!(
                "the plural over `{arg}` never shows the number; \
                 write one message for one and another for several"
            ));
        }
    }
    Ok(())
}

pub(crate) fn punctuation_errors(id: &str, message: &Message) -> Vec<String> {
    let mut errors = Vec::new();
    let texts = std::iter::once((SOURCE_LOCALE, &message.value))
        .chain(message.translations.iter().map(|(locale, text)| (locale.as_str(), text)));
    for (locale, text) in texts {
        if let Some(stop) = doubled_sentence_stop(text) {
            errors.push(format!("{id} [{locale}]: `{stop}` ends one sentence twice"));
        }
        if text.contains("...") {
            errors.push(format!(
                "{id} [{locale}]: `...` is an ellipsis written as three full stops; write `…`"
            ));
        }
        if text.contains('\'') {
            errors.push(format!(
                "{id} [{locale}]: `'` is an apostrophe written as a straight quote; write `’`"
            ));
        }
    }
    // Check the source for dashes. Ukrainian uses a dash in place of “is”.
    if message.value.contains('—') || message.value.contains(" – ") {
        errors.push(format!("{id}: the English source breaks a sentence with a dash"));
    }
    errors
}

/// The marks that end a sentence, in the scripts bae ships.
const SENTENCE_STOPS: &[char] = &['.', '。', '!', '?', '！', '？'];

/// A sentence ended twice: a stop repeated ("。。", "!!") or a full stop beside
/// another stop ("。.", "?."), most often a translator's own full stop kept
/// beside the source's. Three ASCII dots are an ellipsis, which `validate`
/// reports on its own, and "?!" is one deliberate mark, so neither counts.
fn doubled_sentence_stop(text: &str) -> Option<String> {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !SENTENCE_STOPS.contains(&c) {
            continue;
        }
        let mut run = String::from(c);
        while let Some(&next) = chars.peek() {
            if !SENTENCE_STOPS.contains(&next) {
                break;
            }
            run.push(next);
            chars.next();
        }
        let repeats = run.chars().zip(run.chars().skip(1)).any(|(a, b)| a == b);
        let doubled =
            run != "..." && run.chars().count() > 1 && (repeats || run.contains(['.', '。']));
        if doubled {
            return Some(run);
        }
    }
    None
}

/// Hold every message's `translations` table to `TARGET_LOCALES` exactly.
/// Reported per locale rather than per message: a locale added to (or dropped
/// from) the set is wrong in every message at once, and one line per locale is
/// what the reader needs to act on.
pub fn locale_coverage(cat: &Catalog) -> Result<(), Vec<String>> {
    let mut unshipped: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut untranslated: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (id, msg) in &cat.messages {
        for locale in msg.translations.keys() {
            if !TARGET_LOCALES.contains(&locale.as_str()) {
                unshipped.entry(locale).or_default().push(id);
            }
        }
        for locale in TARGET_LOCALES {
            if !msg.translations.contains_key(*locale) {
                untranslated.entry(locale).or_default().push(id);
            }
        }
    }

    let mut errs = Vec::new();
    for (locale, ids) in &unshipped {
        errs.push(format!(
            "`{locale}` is not a shipping locale, but {} message(s) translate it (e.g. `{}`)",
            ids.len(),
            ids[0]
        ));
    }
    for (locale, ids) in &untranslated {
        errs.push(format!(
            "`{locale}` ships, but {} message(s) have no translation for it (e.g. `{}`)",
            ids.len(),
            ids[0]
        ));
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
