//! Lists the fields of what the bridge's screen reads answer, as JSON, from the
//! uniffi metadata of a built bridge: `screen-fields <library>...`, one library
//! that holds every component or the library of each.
//! Each bridge build writes the list beside the bindings it generates, and
//! scripts/check-screen-fields.py holds each app to it.
//!
//! A screen read is an exported object with a `next` method, a stream of fast
//! values among them. Its fields are those of every record and enum that `next`
//! answers, and that the methods of the objects in that answer do. A type that
//! the app also passes to core, as an argument of an exported call or the answer
//! of a call core makes to the app, is left out: core reads the whole of it.
//! A function whose name starts with `bridge_fake_` is a call of an app's fake
//! of core, which no release exports, so what it takes is not passed to core.

use std::collections::{BTreeMap, BTreeSet};

use heck::ToLowerCamelCase;
use uniffi_bindgen::interface::{AsType, ComponentInterface, Field, Type};
use uniffi_bindgen::{BindgenLoader, BindgenPaths, GlobalConfig};

fn main() {
    let mut libraries = std::env::args().skip(1);
    let Some(library) = libraries.next() else {
        eprintln!("usage: screen-fields <bridge library>...");
        std::process::exit(2);
    };
    let loader = BindgenLoader::new(BindgenPaths::default(), GlobalConfig::default())
        .with_further_libraries(libraries.map(Into::into).collect());
    let path = library.as_str().into();
    let components = loader
        .load_metadata(path)
        .and_then(|metadata| loader.load_cis(path, metadata))
        .unwrap_or_else(|error| {
            eprintln!("{library}: {error:#}");
            std::process::exit(1);
        });
    let fields: Vec<serde_json::Value> = Bridge(&components).screen_fields();
    println!("{}", serde_json::json!({ "fields": fields }));
}

/// What an object inside a value stands for.
#[derive(Clone, Copy)]
enum Objects {
    /// In a screen read's answer: the app calls it, so what its methods answer
    /// reaches the app too.
    Called,
    /// In a value the app hands to core: core reads no answer from it.
    HandedBack,
}

struct Bridge<'a>(&'a [ComponentInterface]);

impl Bridge<'_> {
    fn screen_fields(&self) -> Vec<serde_json::Value> {
        let to_core = self.passed_to_core();
        // Each type with fields, and the screen reads that answer it.
        let mut answered: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for component in self.0 {
            for read in component.object_definitions() {
                let methods = read.methods();
                let Some(answer) = methods
                    .iter()
                    .find(|method| method.name() == "next")
                    .and_then(|next| next.return_type())
                else {
                    continue;
                };
                let mut seen = BTreeSet::new();
                self.reach(answer, Objects::Called, &mut seen);
                for name in seen {
                    answered.entry(name).or_default().insert(read.name().to_string());
                }
            }
        }

        let mut fields = Vec::new();
        for (type_name, reads) in answered {
            if to_core.contains(&type_name) {
                continue;
            }
            for component in self.0 {
                if let Some(record) = component.get_record_definition(&type_name) {
                    describe(&mut fields, &type_name, None, record.fields(), &reads);
                }
                if let Some(enumeration) = component.get_enum_definition(&type_name) {
                    for variant in enumeration.variants() {
                        describe(
                            &mut fields,
                            &type_name,
                            Some(variant.name()),
                            variant.fields(),
                            &reads,
                        );
                    }
                }
            }
        }
        fields
    }

    /// The names of the records and enums the app hands to core.
    fn passed_to_core(&self) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        for component in self.0 {
            let mut arguments = Vec::new();
            for function in component.function_definitions() {
                if !function.name().starts_with("bridge_fake_") {
                    arguments.extend(function.arguments());
                }
            }
            for object in component.object_definitions() {
                for method in object.methods() {
                    arguments.extend(method.arguments());
                }
                for constructor in object.constructors() {
                    arguments.extend(constructor.arguments());
                }
            }
            for argument in arguments {
                self.reach(&argument.as_type(), Objects::HandedBack, &mut seen);
            }
            for callback in component.callback_interface_definitions() {
                for answer in callback.methods().iter().filter_map(|method| method.return_type()) {
                    self.reach(answer, Objects::HandedBack, &mut seen);
                }
            }
            for object in component.object_definitions() {
                // A trait the app implements: core reads what it answers.
                if object.has_callback_interface() {
                    for answer in object.methods().iter().filter_map(|method| method.return_type())
                    {
                        self.reach(answer, Objects::HandedBack, &mut seen);
                    }
                }
            }
        }
        seen
    }

    /// Adds to `seen` the name of every record, enum and object that a value of
    /// `start` holds.
    fn reach(&self, start: &Type, objects: Objects, seen: &mut BTreeSet<String>) {
        match start {
            Type::Record { name, .. } => {
                if seen.insert(name.clone()) {
                    for record in self.0.iter().filter_map(|c| c.get_record_definition(name)) {
                        for field in record.fields() {
                            self.reach(&field.as_type(), objects, seen);
                        }
                    }
                }
            }
            Type::Enum { name, .. } => {
                if seen.insert(name.clone()) {
                    for enumeration in self.0.iter().filter_map(|c| c.get_enum_definition(name)) {
                        for variant in enumeration.variants() {
                            for field in variant.fields() {
                                self.reach(&field.as_type(), objects, seen);
                            }
                        }
                    }
                }
            }
            Type::Object { name, .. } if matches!(objects, Objects::Called) => {
                if seen.insert(name.clone()) {
                    let declared = self.0.iter().flat_map(|c| c.object_definitions());
                    for object in declared.filter(|object| object.name() == name) {
                        for method in object.methods() {
                            if let Some(answer) = method.return_type() {
                                self.reach(answer, objects, seen);
                            }
                        }
                    }
                }
            }
            Type::Optional { inner_type }
            | Type::Sequence { inner_type }
            | Type::Set { inner_type }
            | Type::Box { inner_type } => self.reach(inner_type, objects, seen),
            Type::Map { key_type, value_type } => {
                self.reach(key_type, objects, seen);
                self.reach(value_type, objects, seen);
            }
            _ => {}
        }
    }
}

fn describe(
    into: &mut Vec<serde_json::Value>,
    type_name: &str,
    variant: Option<&str>,
    fields: &[Field],
    reads: &BTreeSet<String>,
) {
    for (position, field) in fields.iter().enumerate() {
        let name = field.name();
        assert!(!name.is_empty(), "{type_name}: the bridge names every field of what it answers");
        let id = match variant {
            Some(variant) => format!("{type_name}::{variant}.{name}"),
            None => format!("{type_name}.{name}"),
        };
        into.push(serde_json::json!({
            "id": id,
            "type": type_name,
            "variant": variant,
            "swift_variant": variant.map(|variant| variant.to_lower_camel_case()),
            "property": name.to_lower_camel_case(),
            "position": position,
            "reads": reads,
        }));
    }
}
