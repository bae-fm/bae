//! Compile the bridge and desktop catalogs into data for the Rust formatter.

mod apple;
mod emit;

use std::collections::BTreeMap;
use std::path::Path;

use crate::mf1::{self, Node, PluralCategory, PluralSelector};
use crate::{check, ArgType, Catalog, Message, SOURCE_LOCALE, TARGET_LOCALES};

const CORE: &str = "Core";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Argument {
    Text,
    Integer,
    Signed,
    Unsigned,
}

#[derive(Debug, PartialEq, Eq)]
enum Atom {
    Text(String),
    Slot(usize),
}

#[derive(Debug, PartialEq, Eq)]
enum Part {
    Flat(Atom),
    Plural { slot: usize, cases: Vec<(PluralCategory, Vec<Atom>)> },
}

struct CompiledMessage {
    arguments: Vec<Argument>,
    bridge_order: Option<Vec<String>>,
    forms: Vec<Vec<Part>>,
}

type Table = BTreeMap<String, CompiledMessage>;

fn locales() -> impl Iterator<Item = &'static str> {
    std::iter::once(SOURCE_LOCALE).chain(TARGET_LOCALES.iter().copied())
}

/// Emit one Rust module. The formatter supplies the argument and operation types.
/// Desktop table names come from their filenames. The TOML catalog supplies Core.
pub fn rust_module(
    catalog_path: &Path,
    catalog: &Catalog,
    xcstrings: &[(&Path, &str)],
) -> Result<String, String> {
    let mut tables = BTreeMap::from([(CORE, bridge_messages(catalog, catalog_path)?)]);
    for (path, source) in xcstrings {
        let table = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .filter(|stem| {
                let mut bytes = stem.bytes();
                bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
                    && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            })
            .ok_or_else(|| {
                format!("{}: expected a Rust identifier as the table name", path.display())
            })?;
        if table == CORE {
            return Err(format!("{}: table {CORE} is reserved for TOML", path.display()));
        }
        if tables.contains_key(table) {
            return Err(format!("{}: duplicate table {table}", path.display()));
        }
        tables.insert(table, apple::read(path, table, source)?);
    }
    Ok(emit::module(&tables))
}

fn bridge_messages(catalog: &Catalog, path: &Path) -> Result<Table, String> {
    check::locale_coverage(catalog)
        .map_err(|errors| format!("{} [{CORE}]:\n  {}", path.display(), errors.join("\n  ")))?;
    let mut table = BTreeMap::new();
    for (key, message) in &catalog.messages {
        let source = Location { path, table: CORE, key, locale: SOURCE_LOCALE };
        let english = source.check(parse_mf1(&message.value))?;
        let order = mf1::referenced_args(&english);
        source.check(check_names(&order, message))?;
        let arguments = order
            .iter()
            .map(|name| match message.args[name] {
                ArgType::Str => Argument::Text,
                ArgType::Int => Argument::Integer,
            })
            .collect::<Vec<_>>();
        let mut forms = vec![source.check(compile_mf1(&english, &order, &arguments))?];
        for locale in TARGET_LOCALES {
            let location = Location { locale, ..source };
            let nodes = location.check(parse_mf1(&message.translations[*locale]))?;
            location.check(check_names(&mf1::referenced_args(&nodes), message))?;
            forms.push(location.check(compile_mf1(&nodes, &order, &arguments))?);
        }
        table.insert(key.clone(), CompiledMessage { arguments, bridge_order: Some(order), forms });
    }
    check::validate(catalog)
        .map_err(|errors| format!("{} [{CORE}]:\n  {}", path.display(), errors.join("\n  ")))?;
    Ok(table)
}

#[derive(Clone, Copy)]
struct Location<'a> {
    path: &'a Path,
    table: &'a str,
    key: &'a str,
    locale: &'a str,
}

impl Location<'_> {
    fn check<T>(self, result: Result<T, String>) -> Result<T, String> {
        result.map_err(|error| {
            format!(
                "{} [{} {:?} {}]: {error}",
                self.path.display(),
                self.table,
                self.key,
                self.locale
            )
        })
    }
}

fn nonempty(value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err("message is empty".to_string());
    }
    Ok(())
}

fn parse_mf1(value: &str) -> Result<Vec<Node>, String> {
    nonempty(value)?;
    mf1::parse(value)
}

fn check_names(names: &[String], message: &Message) -> Result<(), String> {
    for name in names {
        if !message.args.contains_key(name) {
            return Err(format!("argument {name:?} is not declared"));
        }
    }
    for name in message.args.keys() {
        if !names.contains(name) {
            return Err(format!("message does not use argument {name:?}"));
        }
    }
    Ok(())
}

fn argument_slot(order: &[String], name: &str) -> usize {
    order.iter().position(|arg| arg == name).expect("argument names were validated")
}

fn compile_mf1(nodes: &[Node], order: &[String], types: &[Argument]) -> Result<Vec<Part>, String> {
    let mut has_plural = false;
    nodes
        .iter()
        .map(|node| {
            let Node::Plural { arg, cases } = node else {
                return Ok(Part::Flat(mf1_atom(node, order, None)?));
            };
            if has_plural {
                return Err("message contains more than one plural".to_string());
            }
            has_plural = true;
            let slot = argument_slot(order, arg);
            if types[slot] != Argument::Integer {
                return Err(format!("plural argument {arg:?} must be Int"));
            }
            let mut compiled = Vec::new();
            for case in cases {
                let PluralSelector::Category(category) = case.selector else {
                    return Err("exact-number plural cases are unsupported".to_string());
                };
                if compiled.iter().any(|(existing, _)| *existing == category) {
                    return Err(format!("duplicate plural category {:?}", category.as_cldr()));
                }
                if case
                    .message
                    .iter()
                    .all(|node| matches!(node, Node::Text(text) if text.trim().is_empty()))
                {
                    return Err(format!("{}: message is empty", category.as_cldr()));
                }
                let atoms = case
                    .message
                    .iter()
                    .map(|node| mf1_atom(node, order, Some(slot)))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|error| format!("{}: {error}", category.as_cldr()))?;
                compiled.push((category, atoms));
            }
            Ok(Part::Plural { slot, cases: compiled })
        })
        .collect()
}

fn mf1_atom(node: &Node, order: &[String], count: Option<usize>) -> Result<Atom, String> {
    match node {
        Node::Text(text) => Ok(Atom::Text(text.clone())),
        Node::Arg(name) => Ok(Atom::Slot(argument_slot(order, name))),
        Node::Pound => {
            count.map(Atom::Slot).ok_or_else(|| "'#' appears outside a plural".to_string())
        }
        Node::Plural { .. } => Err("nested plurals are unsupported".to_string()),
    }
}

#[cfg(test)]
mod tests;
