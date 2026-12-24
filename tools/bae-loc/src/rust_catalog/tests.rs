use std::path::Path;

use serde_json::{json, Value};

use super::{apple, rust_module, Argument, Atom, Part};
use crate::{Catalog, TARGET_LOCALES};

fn unit(value: &str) -> Value {
    json!({"stringUnit": {"state": "translated", "value": value}})
}

fn localizations(source: Option<Value>, translation: Value) -> Value {
    let mut locales = TARGET_LOCALES
        .iter()
        .map(|locale| (locale.to_string(), translation.clone()))
        .collect::<serde_json::Map<_, _>>();
    if let Some(source) = source {
        locales.insert("en".to_string(), source);
    }
    Value::Object(locales)
}

fn table(strings: Value) -> String {
    json!({"sourceLanguage": "en", "version": "1.0", "strings": strings}).to_string()
}

fn entry(key: &str, locales: Value) -> String {
    table(json!({key: {"localizations": locales}}))
}

fn empty_core() -> Catalog {
    Catalog::from_toml("[messages]").unwrap()
}

fn emit(core: &Catalog, tables: &[(&str, &str)]) -> Result<String, String> {
    let inputs: Vec<_> = tables.iter().map(|(path, source)| (Path::new(path), *source)).collect();
    rust_module(Path::new("catalog.toml"), core, &inputs)
}

#[test]
fn sorts_tables_and_keeps_identical_keys_in_distinct_tables() {
    let source = entry("Close", localizations(None, unit("Cerrar")));
    let a = ("Localizable.xcstrings", source.as_str());
    let b = ("Queue.xcstrings", source.as_str());
    let output = emit(&empty_core(), &[a, b]).unwrap();
    assert_eq!(output, emit(&empty_core(), &[b, a]).unwrap());
    assert!(output.contains("Localizable, \"Close\""));
    assert!(output.contains("Queue, \"Close\""));
    assert!(emit(&empty_core(), &[a, ("other/Localizable.xcstrings", &source)])
        .unwrap_err()
        .contains("duplicate table"));
    assert!(emit(&empty_core(), &[("Core.xcstrings", &source)]).unwrap_err().contains("reserved"));

    let duplicated = source.replace("\"Close\":", "\"Close\":{},\"Close\":");
    assert!(emit(&empty_core(), &[("Localizable.xcstrings", &duplicated)])
        .unwrap_err()
        .contains("duplicate key \"Close\""));
}

#[test]
fn apple_english_source_positions_and_escaping() {
    let implicit = "“%1$@” \\ \" %2$llums\n%%";
    let source = table(json!({
        implicit: {"localizations": localizations(None, unit("%2$llums %1$@"))},
        "opaque.key": {"localizations": localizations(Some(unit("Explicit English")), unit("Other"))},
    }));
    let messages = apple::read(Path::new("Localizable.xcstrings"), "Localizable", &source).unwrap();
    let message = &messages[implicit];
    assert_eq!(message.arguments, [Argument::Text, Argument::Unsigned]);
    assert_eq!(
        message.forms[0],
        [
            Part::Flat(Atom::Text("“".into())),
            Part::Flat(Atom::Slot(0)),
            Part::Flat(Atom::Text("” \\ \" ".into())),
            Part::Flat(Atom::Slot(1)),
            Part::Flat(Atom::Text("ms\n%".into())),
        ]
    );
    assert_eq!(
        message.forms[1],
        [
            Part::Flat(Atom::Slot(1)),
            Part::Flat(Atom::Text("ms ".into())),
            Part::Flat(Atom::Slot(0))
        ]
    );
    let output = emit(&empty_core(), &[("Localizable.xcstrings", &source)]).unwrap();
    assert!(output.contains("Explicit English"));
    assert!(output.contains(r#"\\ \" ms\n%"#), "The text pool preserves escape sequences");
}

#[test]
fn apple_locale_can_introduce_a_plural_and_omit_the_printed_count() {
    let mut locales = localizations(None, unit("%llu selected"));
    locales["pl"] = json!({"variations": {"plural": {
        "one": unit("Wybrano jedną pozycję"),
        "other": unit("Wybrano %llu pozycji")
    }}});
    let source = entry("%llu selected", locales);
    let messages = apple::read(Path::new("Localizable.xcstrings"), "Localizable", &source).unwrap();
    let message = &messages["%llu selected"];
    assert_eq!(message.arguments, [Argument::Unsigned]);
    let polish = 1 + TARGET_LOCALES.iter().position(|locale| *locale == "pl").unwrap();
    let [Part::Plural { slot, cases }] = &message.forms[polish][..] else {
        panic!("Expected a whole-message plural")
    };
    assert_eq!(*slot, 0);
    assert_eq!(cases[0].1, [Atom::Text("Wybrano jedną pozycję".into())]);
    assert!(cases[1].1.contains(&Atom::Slot(0)));
}

#[test]
fn apple_rejects_bad_shapes_with_location() {
    let path = "Localizable.xcstrings";
    let en = Some(unit("%1$@ %2$lld"));
    let translated = unit("%2$lld %1$@");
    let bad_cases = [
        (json!({"stringUnit": {"state": "new", "value": "Pending"}}), "translated"),
        (unit(" "), "empty"),
        (unit("%1$@"), "slot"),
        (unit("%1$@ %3$lld"), "slot"),
        (unit("%1$@ %1$lld"), "slot"),
        (unit("%1$@ %2$llu"), "slot"),
        (unit("%1$@ %lld"), "positional"),
        (unit("%1$@ %2$d"), "specifier"),
        (json!({"variations":{"device":{}}}), "device"),
        (json!({"variations":{"plural":{"one": unit("One")}}}), "other"),
    ];
    for (bad, diagnostic) in bad_cases {
        let mut locales = localizations(en.clone(), translated.clone());
        locales["pl"] = bad;
        let source = entry("opaque.key", locales);
        let error = emit(&empty_core(), &[(path, &source)]).unwrap_err();
        for detail in [path, "opaque.key", "pl", diagnostic] {
            assert!(error.contains(detail), "{error}");
        }
    }

    let mut locales = localizations(en, translated);
    locales.as_object_mut().unwrap().remove("pl");
    let source = entry("opaque.key", locales);
    assert!(emit(&empty_core(), &[(path, &source)]).unwrap_err().contains("pl"));
}

fn bridge(source: &str, polish: &str) -> Catalog {
    let translations = TARGET_LOCALES
        .iter()
        .map(|locale| {
            let translation = if *locale == "pl" { polish } else { source };
            format!("\"{locale}\" = {translation:?}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    Catalog::from_toml(&format!(
        "[messages.\"core.test\"]\nargs = {{ name = \"Str\", count = \"Int\" }}\nvalue = {source:?}\ntranslations = {{ {translations} }}"
    )).unwrap()
}

#[test]
fn bridge_plural_keeps_its_slot_and_surrounding_arguments() {
    let catalog = bridge(
        "{name} chose {count, plural, one {one item} other {# items}} today",
        "{count, plural, one {jedną rzecz} few {# rzeczy} other {# rzeczy}} wybiera {name}",
    );
    let messages = super::bridge_messages(&catalog, Path::new("catalog.toml")).unwrap();
    let message = &messages["core.test"];
    assert_eq!(message.arguments, [Argument::Text, Argument::Integer]);
    let polish = 1 + TARGET_LOCALES.iter().position(|locale| *locale == "pl").unwrap();
    let [Part::Plural { slot, cases }, _, Part::Flat(Atom::Slot(0))] = &message.forms[polish][..]
    else {
        panic!("Expected the plural before the name")
    };
    assert_eq!(*slot, 1);
    assert_eq!(cases[0].1, [Atom::Text("jedną rzecz".into())]);
    assert!(cases[1].1.contains(&Atom::Slot(1)));
    let output = emit(&catalog, &[]).unwrap();
    assert!(output.contains("Core, \"core.test\""));
    assert!(output.contains("(\"core.test\", 0, &["));
}

#[test]
fn bridge_rejects_invalid_translations() {
    let source = "{name} {count}";
    for invalid in [
        "",
        "{count}",
        "{name} {missing}",
        "{count} {name, plural, other {#}}",
        "{name} {count, plural, one {#} one {#} other {#}}",
        "{name} {count, plural, =0 {none} other {#}}",
        "{name} {count, plural, one {one}}",
        "{name} {count, plural, one {one} other {many}}",
        "{name} {count, plural, other {{count, plural, other {#}}}}",
        "{name} {count, plural, other {#}} {count, plural, other {#}}",
    ] {
        let error = emit(&bridge(source, invalid), &[]).unwrap_err();
        for detail in ["catalog.toml", "Core", "core.test", "pl"] {
            assert!(error.contains(detail), "{error}");
        }
    }
}

#[test]
fn emits_shipping_bridge_catalog() {
    let catalog =
        Catalog::from_toml(include_str!("../../../../bae-bridge/loc/catalog.toml")).unwrap();
    let output = emit(&catalog, &[]).unwrap();
    assert!(output.contains("pub(super) static LOCALES"));
    assert!(output.contains("pub(super) static CORE_IDS"));
    assert!(output.contains("macro_rules! text"));
}
