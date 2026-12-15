use super::*;
use std::os::unix::fs::PermissionsExt;

const PROFILE: &str = r#"
library_name = "dev"
creator_name = "Dev Creator"
identify_automatically = false
import_when_identified = true

[s3]
endpoint = "https://storage.example.test"
region = "region-1"
bucket = "bucket-name"
access_key_id = "access-key-id"
secret_access_key = "secret-access-key"

[discogs]
token = "discogs-token"
"#;

fn write(dir: &bae_util::test_files::TestFolder, text: &str, mode: u32) -> PathBuf {
    let path = dir.write("profile.toml", text);
    dir.set_permissions("profile.toml", std::fs::Permissions::from_mode(mode));
    path
}

#[test]
fn a_private_profile_reads_into_the_library_it_describes() {
    let dir = bae_util::test_files::TestFolder::new();
    let profile = DevResetProfile::read(&write(&dir, PROFILE, 0o600)).unwrap();

    assert_eq!(profile.library_name.as_str(), "dev");
    assert_eq!(profile.creator_name.as_str(), "Dev Creator");
    assert!(!profile.identify_automatically);
    assert!(profile.import_when_identified);
    assert_eq!(profile.discogs_token, "discogs-token");
    assert_eq!(profile.s3.bucket, "bucket-name");
    assert_eq!(profile.s3.region, "region-1");
    assert_eq!(profile.s3.endpoint.as_deref(), Some("https://storage.example.test"));
    assert_eq!(profile.s3.access_key, "access-key-id");
    assert_eq!(profile.s3.secret_key, "secret-access-key");
    assert!(profile.s3.profile.is_none());
}

#[test]
fn a_profile_others_can_read_is_refused() {
    let dir = bae_util::test_files::TestFolder::new();
    let error = DevResetProfile::read(&write(&dir, PROFILE, 0o644))
        .err()
        .expect("a readable profile is refused");

    assert!(matches!(error, DevResetProfileError::Exposed { mode: 0o644, .. }));
}

#[test]
fn an_empty_credential_is_refused_by_name() {
    let dir = bae_util::test_files::TestFolder::new();
    let text = PROFILE.replace("\"secret-access-key\"", "\"\"");
    let error = DevResetProfile::read(&write(&dir, &text, 0o600))
        .err()
        .expect("an empty secret is refused");

    assert!(matches!(error, DevResetProfileError::Empty { field: "s3.secret_access_key", .. }));
}

/// A dev library takes a whole bucket, so a profile still naming a key
/// prefix is refused before the reset removes anything.
#[test]
fn a_profile_naming_a_key_prefix_is_refused() {
    let dir = bae_util::test_files::TestFolder::new();
    let text = PROFILE
        .replace("bucket = \"bucket-name\"\n", "bucket = \"bucket-name\"\nkey_prefix = \"dev\"\n");
    let error =
        DevResetProfile::read(&write(&dir, &text, 0o600)).err().expect("a key prefix is refused");

    let DevResetProfileError::Malformed { message, .. } = &error else {
        panic!("expected a malformed profile, got {error}");
    };
    assert!(message.contains("key_prefix"), "{message}");
}

/// toml's own message quotes the offending line; the profile's error must
/// not, since that line may hold a credential.
#[test]
fn a_malformed_profile_names_the_line_without_repeating_it() {
    let dir = bae_util::test_files::TestFolder::new();
    let text = PROFILE.replace(
        "secret_access_key = \"secret-access-key\"",
        "secret_access_key = secret-access-key",
    );
    let error = DevResetProfile::read(&write(&dir, &text, 0o600))
        .err()
        .expect("a malformed profile is refused");

    let DevResetProfileError::Malformed { line, .. } = &error else {
        panic!("expected a malformed profile, got {error}");
    };
    let malformed = text
        .lines()
        .position(|text_line| text_line.starts_with("secret_access_key"))
        .expect("the profile has the secret key's line");
    assert_eq!(*line, Some(malformed + 1));
    assert!(!error.to_string().contains("secret-access-key"));
}

#[test]
fn an_unknown_field_is_refused() {
    let dir = bae_util::test_files::TestFolder::new();
    let text = format!("{PROFILE}\n[other]\nkey = \"value\"\n");
    let error = DevResetProfile::read(&write(&dir, &text, 0o600))
        .err()
        .expect("an unknown section is refused");

    assert!(matches!(error, DevResetProfileError::Malformed { .. }));
}
