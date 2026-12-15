use super::*;

#[test]
fn an_unknown_key_is_refused_by_name() {
    let error =
        crate_schema("bae-records", "[[part]]\nsql = [\"a.sql\"]\nfunctons = [\"crate::A\"]\n")
            .unwrap_err()
            .to_string();
    assert!(error.contains("bae-records/schema.toml"), "{error}");
    assert!(error.contains("functons"), "{error}");
}

#[test]
fn synced_without_namespaces_is_refused_by_name() {
    let error = crate_schema(
        "bae-members",
        "[[part]]\nsql = [\"a.sql\"]\nsynced = { tables = \"crate::synced::synced_tables\" }\n",
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("bae-members/schema.toml"), "{error}");
    assert!(error.contains("namespaces"), "{error}");
}

#[test]
fn a_desktop_function_is_gated_where_a_part_lists_it() {
    let rust = crate_schema(
        "bae-records",
        r#"
[[function]]
static = "LENGTHS_DISAGREE"
name = "bae_lengths_disagree"
arguments = 2
version = 1
compute = "crate::lengths_disagree"
desktop = true

[[part]]
sql = ["a.sql"]
functions = ["crate::LENGTHS_DISAGREE", "bae_store::NAME_KEY"]
"#,
    )
    .unwrap();
    assert!(rust.contains("#[cfg(desktop)]\npub(crate) static LENGTHS_DISAGREE"), "{rust}");
    assert!(
        rust.contains("PART_1_FUNCTIONS: &[&bae_store::SchemaFunction] = &[\n#[cfg(desktop)]\n&crate::LENGTHS_DISAGREE,\n&bae_store::NAME_KEY,"),
        "{rust}"
    );
}

#[test]
fn the_library_gates_its_desktop_only_crates() {
    let rust = library_schema(
        "crates = [\"bae-records\", \"bae-import\"]\ndesktop_only = [\"bae-import\"]\n",
    )
    .unwrap();
    assert!(rust.contains("bae_records::SCHEMA_PARTS,\n#[cfg(desktop)]\nbae_import::SCHEMA_PARTS,"));
}

#[test]
fn a_part_carries_the_fingerprint_its_build_wrote() {
    let rust =
        crate_schema("bae-records", "[[part]]\nsql = [\"a.sql\"]\n[[part]]\nsql = [\"b.sql\"]\n")
            .unwrap();
    for number in [1, 2] {
        assert!(
            rust.contains(&format!(
                "], include_str!(concat!(env!(\"OUT_DIR\"), \"/fingerprints/part_{number}.txt\")))"
            )),
            "{rust}"
        );
    }
}

#[test]
fn a_test_part_is_a_const_that_only_tests_build() {
    let rust = crate_schema(
        "bae-records",
        "[[test_part]]\nstatic = \"WORKS_BY_TITLE\"\nsql = [\"src/works_by_title.sql\"]\n",
    )
    .unwrap();
    assert!(
        rust.contains("#[cfg(any(test, feature = \"test-utils\"))]\npub const WORKS_BY_TITLE: bae_store::SchemaPart"),
        "{rust}"
    );
    assert!(rust.contains("\"/fingerprints/test_WORKS_BY_TITLE.txt\""), "{rust}");
}

#[test]
fn a_test_part_without_sql_is_refused_by_name() {
    let error = crate_schema("bae-records", "[[test_part]]\nstatic = \"EMPTY\"\nsql = []\n")
        .unwrap_err()
        .to_string();
    assert!(error.contains("EMPTY"), "{error}");
}

#[test]
fn a_part_of_host_tables_alone_declares_them() {
    let rust = crate_schema("bae-records", "[[part]]\nhost_tables = [\"src/held.sql\"]\n").unwrap();
    assert!(
        rust.contains(".host_tables(&[\ninclude_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/\", \"src/held.sql\")),\n])"),
        "{rust}"
    );
}

#[test]
fn a_part_without_sql_or_host_tables_is_refused() {
    let error = crate_schema("bae-records", "[[part]]\nsql = []\n").unwrap_err().to_string();
    assert!(error.contains("[[part]] number 1"), "{error}");
}
