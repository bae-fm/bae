//! The workspace's check of columns for SQL alone: a step of its own, apart
//! from every crate's build. A fragment's columns are for the statements that
//! spread it, which can be in any crate above it, and a crate's build sees
//! only the fragments of the crates below it. So the step compiles every
//! crate that runs the build step, each after the crates it depends on, as
//! their builds do for a desktop, and gives coven's check the fragments
//! manifest of each.

use super::{read_file, read_text, setup_of};
use bae_schema_manifest::migration;
use sqlive_compose::compiler::{compile_crate, unread_sql_columns, Input, Views};
use std::collections::BTreeMap;
use std::path::Path;

/// Each column that a fragment of the workspace at `root` declares for SQL
/// alone and no statement of any crate names, as a line of text that names
/// the fragment's call; or why the step could not tell.
pub fn unnamed_sql_columns(root: &Path) -> Result<Vec<String>, String> {
    let workspace = |path: &Path| read_file(&root.join(path));
    let setup = setup_of(&migration(&workspace, true).map_err(|error| error.to_string())?);
    let crates = step_crates(root)?;
    let mut manifests: BTreeMap<String, String> = BTreeMap::new();
    for name in compile_order(&crates)? {
        let crate_dir = root.join(&name);
        let source_reader = |path: &str| read_text(&crate_dir.join(path));
        let output = compile_crate(Input {
            crate_name: name.clone(),
            macros_crate: "coven".to_owned(),
            source_reader: &source_reader,
            manifests: crates[&name].iter().map(|below| manifests[below].clone()).collect(),
            setup: setup.clone(),
            // Each crate compiles its fragments as views, as every crate did before
            // the compiler took this choice.
            views: Views::InSchema,
        })
        .map_err(|errors| {
            errors.iter().map(|error| format!("{name}: {error}")).collect::<Vec<_>>().join("\n")
        })?;
        manifests.insert(name, output.manifest);
    }
    let every: Vec<String> = manifests.into_values().collect();
    let unread = unread_sql_columns(&every).map_err(|error| error.to_string())?;
    Ok(unread.iter().map(ToString::to_string).collect())
}

/// Each workspace member that runs the build step, which its `links` key
/// says, with the members of that kind it depends on: the crates whose
/// fragments Cargo hands its build.
fn step_crates(root: &Path) -> Result<BTreeMap<String, Vec<String>>, String> {
    let workspace = toml_of(root, Path::new("Cargo.toml"))?;
    let members = workspace
        .get("workspace")
        .and_then(|table| table.get("members"))
        .and_then(toml::Value::as_array)
        .ok_or("the workspace's Cargo.toml lists its members")?;
    let mut manifests = BTreeMap::new();
    for member in members.iter().filter_map(toml::Value::as_str) {
        let manifest = toml_of(root, &Path::new(member).join("Cargo.toml"))?;
        let links = manifest.get("package").and_then(|package| package.get("links"));
        if links.and_then(toml::Value::as_str) == Some(&format!("{}_sql", member.replace('-', "_")))
        {
            manifests.insert(member.to_owned(), manifest);
        }
    }
    let names: Vec<String> = manifests.keys().cloned().collect();
    Ok(manifests
        .into_iter()
        .map(|(name, manifest)| {
            let below = names
                .iter()
                .filter(|other| **other != name && depends_on(&manifest, other))
                .cloned()
                .collect();
            (name, below)
        })
        .collect())
}

/// Whether `manifest` lists `name` among its dependencies, for every target:
/// a desktop's build holds them all.
fn depends_on(manifest: &toml::Value, name: &str) -> bool {
    let listed = |table: Option<&toml::Value>| {
        table
            .and_then(|table| table.get("dependencies"))
            .is_some_and(|deps| deps.get(name).is_some())
    };
    let targets = manifest.get("target").and_then(toml::Value::as_table);
    listed(Some(manifest))
        || targets.is_some_and(|targets| targets.values().any(|t| listed(Some(t))))
}

/// The crates in an order where each comes after every crate it depends on.
fn compile_order(crates: &BTreeMap<String, Vec<String>>) -> Result<Vec<String>, String> {
    let mut order: Vec<String> = Vec::new();
    while order.len() < crates.len() {
        let ready = crates.iter().find(|(name, below)| {
            !order.contains(name) && below.iter().all(|other| order.contains(other))
        });
        let Some((name, _)) = ready else {
            return Err("the crates that run the build step depend on each other in a cycle".into());
        };
        order.push(name.clone());
    }
    Ok(order)
}

fn toml_of(root: &Path, path: &Path) -> Result<toml::Value, String> {
    let text = read_file(&root.join(path)).map_err(|error| error.to_string())?;
    toml::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
}
