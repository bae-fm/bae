use std::path::Path;

use super::{check_crate, foreign_reads, shipped, views_of};
use crate::domains::Domains;
use bae_schema_manifest::{CrateFolders, ManifestError, Members};
use sqlive_compose::compiler::{compile_crate, Input, Setup, Views};

const POLICY: &str = r#"
[database]
capability = "SQLite"

[[database.domains]]
name = "records"
owner = "bae_records::Records"
homes = ["core/bae-music/src/records.rs"]
tables = ["probe_books"]

[[database.domains]]
name = "people"
owner = "bae_members::Profiles"
homes = ["core/bae-music/src/people.rs"]
tables = ["probe_reviews"]
"#;

const SCHEMA: &str = "
    CREATE TABLE probe_books (id TEXT PRIMARY KEY NOT NULL, title TEXT NOT NULL) STRICT;
    CREATE TABLE probe_reviews (book_id TEXT PRIMARY KEY NOT NULL, stars INTEGER NOT NULL) STRICT;
";

const RECORDS: &str = r##"
coven::fragment!(
    BookTitle(id: String),
    r#"SELECT book.title AS title FROM probe_books AS book WHERE book.id = :id"#
);
"##;

/// The refusals of the crate `bae-music`, which sits in `core/`, whose records domain holds
/// [`RECORDS`] and whose people domain holds the source `people`.
fn refusals(people: &str) -> Vec<String> {
    let compiled = compile_crate(Input {
        crate_name: "bae-music".to_owned(),
        macros_crate: "coven".to_owned(),
        source_reader: &|path| match path {
            "src/lib.rs" => Ok("mod people;\nmod records;\n".to_owned()),
            "src/people.rs" => Ok(people.to_owned()),
            "src/records.rs" => Ok(RECORDS.to_owned()),
            _ => Err(std::io::ErrorKind::NotFound.into()),
        },
        manifests: Vec::new(),
        setup: Setup {
            sql: vec![SCHEMA.to_owned()],
            functions: Vec::new(),
            collations: Vec::new(),
        },
        views: Views::InSchema,
        cfgs: Default::default(),
        test_features: Vec::new(),
    })
    .unwrap_or_else(|errors| panic!("{errors:?}"));
    foreign_reads(
        Path::new("core/bae-music"),
        &Domains::from_policy(POLICY).unwrap(),
        &compiled.calls,
    )
}

#[test]
fn a_read_that_names_another_domains_table_is_refused_with_the_domain() {
    let refused = refusals(
        r##"coven::read!(
    Rated(id: String),
    r#"SELECT review.stars AS stars, book.title AS title FROM probe_reviews AS review
       JOIN probe_books AS book ON book.id = review.book_id WHERE review.book_id = :id"#
);
"##,
    );
    assert_eq!(
        refused,
        ["core/bae-music/src/people.rs:1: read! Rated reads probe_books, a table of the domain \"records\", \
          whose homes don't hold this file; read it through a fragment of that domain"]
    );
}

#[test]
fn a_write_that_reads_another_domains_table_is_refused_with_the_domain() {
    let refused = refusals(
        r##"coven::write!(
    RateEveryBook(stars: i64),
    r#"INSERT INTO probe_reviews (book_id, stars) SELECT book.id, :stars FROM probe_books AS book"#
);
"##,
    );
    assert_eq!(
        refused,
        ["core/bae-music/src/people.rs:1: write! RateEveryBook reads probe_books, a table of the domain \
          \"records\", whose homes don't hold this file; read it through a fragment of that domain"]
    );
}

#[test]
fn a_read_that_spreads_another_domains_fragment_passes() {
    let refused = refusals(
        r##"coven::read!(
    Rated(id: String),
    r#"SELECT review.stars AS stars, book.* FROM probe_reviews AS review
       JOIN @crate::records::BookTitle(id: :id) AS book ON 1 WHERE review.book_id = :id"#
);
"##,
    );
    assert_eq!(refused, Vec::<String>::new());
}

/// What a build for `target_os` ships, of a crate that both devices hold.
fn shipped_to(target_os: &str) -> Result<&'static str, String> {
    shipped_by(target_os, false)
}

/// What a build for `target_os` ships, of a crate that both devices hold,
/// when `phone` says the build is the phones' build on that host.
fn shipped_by(target_os: &str, phone: bool) -> Result<&'static str, String> {
    shipped(
        "bae-music",
        bae_desktop_cfg::is_desktop(target_os, phone),
        Some("desktop"),
        Some("phone"),
    )
}

#[test]
fn a_phone_build_on_a_macos_host_ships_the_phone_compile() {
    assert_eq!(shipped_by("macos", true), Ok("phone"));
}

#[test]
fn an_ios_build_ships_the_phone_compile() {
    assert_eq!(shipped_to("ios"), Ok("phone"));
}

#[test]
fn an_android_build_ships_the_phone_compile() {
    assert_eq!(shipped_to("android"), Ok("phone"));
}

#[test]
fn a_macos_build_ships_the_desktop_compile() {
    assert_eq!(shipped_to("macos"), Ok("desktop"));
}

#[test]
fn a_linux_build_ships_the_desktop_compile() {
    assert_eq!(shipped_to("linux"), Ok("desktop"));
}

#[test]
fn a_windows_build_ships_the_desktop_compile() {
    assert_eq!(shipped_to("windows"), Ok("desktop"));
}

#[test]
fn a_phone_build_of_a_crate_no_phone_holds_fails_naming_the_crate() {
    let refused = shipped("bae-import", false, Some("desktop"), None);
    assert_eq!(
        refused,
        Err("bae-import is built for a phone target, but no phone's library holds it".to_owned())
    );
}

#[test]
fn a_desktop_build_of_a_crate_no_phone_holds_ships_the_desktop_compile() {
    assert_eq!(shipped("bae-import", true, Some("desktop"), None), Ok("desktop"));
}

#[test]
fn only_a_crate_the_schema_lists_keeps_its_fragments_as_views() {
    let members = Members {
        folders: CrateFolders::from_root_manifest("[workspace]").unwrap(),
        crates: vec!["bae-records".to_owned()],
        desktop_only: Vec::new(),
        desktop_readers: Vec::new(),
    };
    assert!(matches!(views_of(&members, "bae-records"), Views::InSchema));
    assert!(matches!(views_of(&members, "bae-subsonic"), Views::Absent));
}

/// The workspace of a library of two domains: `bae-both`, which every device
/// holds, and `bae-desk`, whose table only a desktop's library has. Its
/// crates sit in `core/` and `bae-app-base` in `apps/`.
fn two_device_workspace(path: &std::path::Path) -> Result<String, ManifestError> {
    let name = path.to_str().expect("the workspace's paths are text");
    let text = match name.replace(std::path::MAIN_SEPARATOR, "/").as_str() {
        "owner-construction-check.toml" => "[database]\ncapability = \"SQLite\"\ndomains = []\n",
        "Cargo.toml" => {
            "[workspace]\n[workspace.dependencies]\nbae-app-base = { path = \"apps/bae-app-base\" }\n\
             bae-both = { path = \"core/bae-both\" }\nbae-desk = { path = \"core/bae-desk\" }\n"
        }
        "apps/bae-app-base/schema.toml" => {
            "crates = [\"bae-both\", \"bae-desk\"]\ndesktop_only = [\"bae-desk\"]\n"
        }
        "core/bae-both/schema.toml" => "[[part]]\nsql = [\"both.sql\"]\n",
        "core/bae-both/both.sql" => "CREATE TABLE both_books (id TEXT PRIMARY KEY NOT NULL) STRICT;",
        "core/bae-desk/schema.toml" => "[[part]]\nsql = [\"desk.sql\"]\n",
        "core/bae-desk/desk.sql" => "CREATE TABLE desk_scans (id TEXT PRIMARY KEY NOT NULL) STRICT;",
        other => panic!("the build reads no {other}"),
    };
    Ok(text.to_owned())
}

/// The fragments the crate `name`, whose `src/lib.rs` is `lib`, hands on from
/// a desktop build that is given `manifests`.
fn desktop_build_of(name: &str, lib: &str, manifests: &[String]) -> Result<String, String> {
    let sources = |path: &str| match path {
        "src/lib.rs" => Ok(lib.to_owned()),
        _ => Err(std::io::ErrorKind::NotFound.into()),
    };
    check_crate(
        name,
        &Path::new("core").join(name),
        true,
        &two_device_workspace,
        &sources,
        manifests,
    )
    .map(|checked| checked.output.manifest)
}

/// An interface that every device builds reads a desktop-only domain's table
/// through that domain's fragment, under `#[cfg(desktop)]`: only the desktop
/// schema checks the read. The domain's fragment, which reads no input, is a
/// view that the phone's schema can't create.
#[test]
fn a_desktop_read_of_a_crate_a_phone_holds_is_checked_against_the_desktop_schema_alone() {
    let desk = desktop_build_of(
        "bae-desk",
        r##"coven::fragment!(
    Scans { id: String },
    r#"SELECT scan.id FROM desk_scans AS scan"#
);
"##,
        &[],
    )
    .unwrap();
    let interface = r##"#[cfg(desktop)]
coven::read!(
    EveryScan,
    r#"SELECT scans.* FROM @bae_desk::Scans AS scans"#
);
"##;
    desktop_build_of("bae-interface", interface, &[desk]).unwrap();
}

/// A phone build is given no fragment of a desktop-only crate, which it does
/// not depend on, and checks no call against the desktop schema.
#[test]
fn a_phone_build_checks_no_call_that_only_a_desktop_build_compiles() {
    let sources = |path: &str| match path {
        "src/lib.rs" => Ok(r##"#[cfg(desktop)]
coven::read!(
    EveryScan,
    r#"SELECT scans.* FROM @bae_desk::Scans AS scans"#
);
"##
        .to_owned()),
        _ => Err(std::io::ErrorKind::NotFound.into()),
    };
    let checked = check_crate(
        "bae-interface",
        Path::new("core/bae-interface"),
        false,
        &two_device_workspace,
        &sources,
        &[],
    );
    assert_eq!(checked.err(), None);
}
