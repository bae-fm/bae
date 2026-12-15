use super::*;
use std::collections::BTreeMap;

fn files(entries: &[(&str, &str)]) -> BTreeMap<PathBuf, String> {
    entries.iter().map(|(path, text)| (PathBuf::from(path), (*text).to_owned())).collect()
}

fn read(files: &BTreeMap<PathBuf, String>, path: &Path) -> Result<String, ManifestError> {
    files.get(path).cloned().ok_or_else(|| ManifestError::unreadable(path, &"no such file"))
}

/// A workspace whose crates sit in folders that no crate's name gives:
/// bae-app-base in `apps-root/`, the others in `core/`.
fn library() -> BTreeMap<PathBuf, String> {
    files(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = []\n[workspace.dependencies]\nserde = \"1\"\nbae-app-base = { path = \"apps-root/bae-app-base\" }\n\
             bae-store = { path = \"core/bae-store\" }\nbae-a = { path = \"core/bae-a\" }\n\
             bae-b = { path = \"core/bae-b\" }\n",
        ),
        (
            "apps-root/bae-app-base/schema.toml",
            "crates = [\"bae-store\", \"bae-a\", \"bae-b\"]\ndesktop_only = [\"bae-b\"]\n",
        ),
        (
            "core/bae-store/schema.toml",
            "[[function]]\nstatic = \"S\"\nname = \"bae_s\"\narguments = 1\nversion = 1\ncompute = \"crate::s\"\n\
             [[collation]]\nstatic = \"C\"\nname = \"bae_c\"\nversion = 1\ncompare = \"crate::c\"\n",
        ),
        (
            "core/bae-a/schema.toml",
            "[[function]]\nstatic = \"D\"\nname = \"bae_d\"\narguments = 2\nversion = 1\n\
             compute = \"crate::d\"\ndesktop = true\n[[part]]\nsql = [\"a.sql\", \"b.sql\"]\n\
             functions = [\"bae_store::S\", \"crate::D\"]\ncollations = [\"bae_store::C\"]\n",
        ),
        ("core/bae-a/a.sql", "CREATE TABLE a (id TEXT);"),
        ("core/bae-a/b.sql", "CREATE TABLE b (id TEXT);"),
        (
            "core/bae-b/schema.toml",
            "[[part]]\nsql = [\"c.sql\"]\n[[test_part]]\nstatic = \"T\"\nsql = [\"t.sql\"]\n",
        ),
        ("core/bae-b/t.sql", "CREATE INDEX t ON c(id);"),
        ("core/bae-b/c.sql", "CREATE TABLE c (id TEXT);"),
    ])
}

#[test]
fn a_desktop_migration_runs_every_crates_sql_in_crate_order() {
    let files = library();
    let migration = migration(&|path| read(&files, path), true).unwrap();
    assert_eq!(
        migration.sql,
        ["CREATE TABLE a (id TEXT);", "CREATE TABLE b (id TEXT);", "CREATE TABLE c (id TEXT);"]
    );
    let functions: Vec<_> = migration.functions.iter().map(|f| (&*f.name, f.arguments)).collect();
    assert_eq!(functions, [("bae_s", 1), ("bae_d", 2)]);
    assert_eq!(migration.collations, ["bae_c"]);
}

#[test]
fn a_phone_migration_leaves_out_the_desktop_only_crates_and_functions() {
    let files = library();
    let migration = migration(&|path| read(&files, path), false).unwrap();
    assert_eq!(migration.sql, ["CREATE TABLE a (id TEXT);", "CREATE TABLE b (id TEXT);"]);
    let names: Vec<_> = migration.functions.iter().map(|f| &*f.name).collect();
    assert_eq!(names, ["bae_s"]);
}

#[test]
fn each_crate_is_read_from_the_folder_the_root_manifest_gives_it() {
    let files = library();
    let migration = migration(&|path| read(&files, path), true).unwrap();
    assert_eq!(
        migration.files.iter().map(|file| file.to_string_lossy().into_owned()).collect::<Vec<_>>()
            [..4],
        [
            "Cargo.toml",
            "apps-root/bae-app-base/schema.toml",
            "core/bae-store/schema.toml",
            "core/bae-a/schema.toml"
        ]
    );
}

#[test]
fn a_listed_crate_the_root_manifest_gives_no_path_is_refused_by_name() {
    let mut files = library();
    files.insert(
        PathBuf::from("Cargo.toml"),
        "[workspace.dependencies]\nbae-app-base = { path = \"apps-root/bae-app-base\" }\n"
            .to_owned(),
    );
    let error = migration(&|path| read(&files, path), true).unwrap_err().to_string();
    assert!(error.contains("bae-store"), "{error}");
}

#[test]
fn a_file_the_migration_names_but_cannot_read_is_refused_by_path() {
    let mut files = library();
    files.remove(Path::new("core/bae-a/b.sql"));
    let error = migration(&|path| read(&files, path), true).unwrap_err().to_string();
    assert!(error.contains("core/bae-a/b.sql"), "{error}");
}

#[test]
fn a_crate_outside_the_library_list_is_built_for_every_device() {
    let files = library();
    let members = members(&|path| read(&files, path)).unwrap();
    assert!(members.on_phone("bae-store"));
    assert!(members.on_phone("bae-a"));
    assert!(!members.on_phone("bae-b"));
}

#[test]
fn each_part_indexes_its_sql_texts_functions_and_collations() {
    let files = library();
    let desktop = migration(&|path| read(&files, path), true).unwrap();
    let a = &desktop.parts[0];
    assert_eq!((a.crate_name.as_str(), a.number, a.sql.clone()), ("bae-a", 1, 0..2));
    assert_eq!(a.functions, [0, 1]);
    assert_eq!(a.collations, [0]);
    assert_eq!(desktop.parts[1].sql, 2..3);
    // A phone's part leaves out the function its device lacks.
    let phone = migration(&|path| read(&files, path), false).unwrap();
    assert_eq!(phone.parts[0].functions, [0]);
    assert_eq!(phone.parts.len(), 1);
}

#[test]
fn a_test_part_reads_its_sql_and_is_no_part_of_the_migration() {
    let files = library();
    let migration = migration(&|path| read(&files, path), true).unwrap();
    assert_eq!(migration.sql.len(), 3);
    let [test] = migration.test_parts.as_slice() else { panic!("one test part") };
    assert_eq!((test.crate_name.as_str(), test.static_name.as_str()), ("bae-b", "T"));
    assert_eq!(test.sql, ["CREATE INDEX t ON c(id);"]);
    assert!(migration.files.contains(&PathBuf::from("core/bae-b/t.sql")));
}

#[test]
fn a_part_naming_an_undeclared_function_is_refused_by_name() {
    let mut files = library();
    files.insert(
        PathBuf::from("core/bae-b/schema.toml"),
        "[[part]]\nsql = [\"c.sql\"]\nfunctions = [\"crate::MISSING\"]\n".to_owned(),
    );
    let error = migration(&|path| read(&files, path), true).unwrap_err().to_string();
    assert!(error.contains("MISSING"), "{error}");
}

#[test]
fn a_device_schema_refuses_overloads_of_the_same_sql_function() {
    let mut files = library();
    files.insert(
        PathBuf::from("core/bae-b/schema.toml"),
        r#"
[[function]]
static = "S_TWO"
name = "BAE_S"
arguments = 2
version = 1
compute = "crate::s_two"

[[part]]
sql = ["c.sql"]
functions = ["bae_store::S"]

[[part]]
sql = ["d.sql"]
functions = ["crate::S_TWO"]
"#
        .to_owned(),
    );
    files.insert(PathBuf::from("core/bae-b/d.sql"), "CREATE TABLE d (id TEXT);".to_owned());
    let error = migration(&|path| read(&files, path), true).unwrap_err().to_string();
    assert!(error.contains("SQL function bae_s appears with 1 and 2 arguments"), "{error}");
}

#[test]
fn a_host_table_is_declared_beside_the_migration_and_no_part_of_its_sql() {
    let mut files = library();
    files.insert(
        PathBuf::from("core/bae-b/schema.toml"),
        "[[part]]\nsql = [\"c.sql\"]\nhost_tables = [\"h.sql\"]\n".to_owned(),
    );
    files.insert(
        PathBuf::from("core/bae-b/h.sql"),
        "CREATE TABLE h (id TEXT PRIMARY KEY);".to_owned(),
    );
    let desktop = migration(&|path| read(&files, path), true).unwrap();
    assert_eq!(desktop.host_tables, ["CREATE TABLE h (id TEXT PRIMARY KEY);"]);
    assert_eq!(desktop.sql.len(), 3);
    assert!(desktop.files.contains(&PathBuf::from("core/bae-b/h.sql")));
    let phone = migration(&|path| read(&files, path), false).unwrap();
    assert!(phone.host_tables.is_empty(), "{:?}", phone.host_tables);
}

#[test]
fn a_desktop_reader_outside_the_library_list_is_built_for_no_phone() {
    let members = Members {
        folders: CrateFolders::from_root_manifest("[workspace]").unwrap(),
        crates: vec!["bae-store".to_owned()],
        desktop_only: Vec::new(),
        desktop_readers: vec!["bae-c".to_owned()],
    };
    assert!(members.on_phone("bae-store"));
    assert!(!members.on_phone("bae-c"));
}
