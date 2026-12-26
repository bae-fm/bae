use super::*;
use bae_diagnostics::RecordingBugReporter;

/// The crash reporter is told the step, the kind of failure and the file's
/// format, never the path, which the error's text names.
#[test]
fn an_input_that_fails_is_left_out_and_reported_without_its_path() {
    let (inputs, bugs) = reporting_inputs();
    let path = Path::new("/music/Invented Artist/notes.txt");

    let read: Option<()> = inputs.read(InputRead::TextFile, path, || {
        Err(LeftOut::io(&std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            format!("{} is locked", path.display()),
        )))
    });

    assert_eq!(read, None);
    assert!(inputs.left_out(path));
    assert!(!inputs.all_read());
    assert_eq!(bugs.reports()[0].0, "identify: text file");
    assert_eq!(
        report_fields(&bugs),
        [[
            ("kind", "std::io::ErrorKind::PermissionDenied".to_string()),
            ("file_format", "text".to_string()),
        ]]
    );
}

/// A report says whether the input's watched folder is on a network drive,
/// where a share that went away reads as a file that is gone.
#[test]
fn an_input_on_a_network_volume_says_so() {
    let bugs = std::sync::Arc::new(RecordingBugReporter::default());
    let inputs = FolderInputs::new(
        Diagnostics::noop().reporting_bugs_to(bugs.clone()),
        Some(VolumeKind::Network),
    );

    inputs.leave_out(
        InputRead::AudioTags,
        Path::new("/share/01.flac"),
        LeftOut::io(&std::io::Error::from_raw_os_error(2)),
    );

    assert_eq!(
        report_fields(&bugs),
        [[
            ("kind", "std::io::ErrorKind::NotFound".to_string()),
            ("system_error", "2".to_string()),
            ("file_format", "flac".to_string()),
            ("on_network_volume", "true".to_string()),
        ]]
    );
}

/// A read that panics leaves its input out as one that fails does. The panic
/// hook reports the panic, so the read reports nothing more.
#[test]
fn an_input_whose_read_panics_is_left_out_and_the_next_one_is_read() {
    let (inputs, bugs) = reporting_inputs();

    let read: Option<()> = inputs
        .read(InputRead::AudioTags, Path::new("01.flac"), || panic!("a tag reader that panics"));

    assert_eq!(read, None);
    assert!(inputs.left_out(Path::new("01.flac")));
    assert_eq!(inputs.read(InputRead::AudioTags, Path::new("02.flac"), || Ok(2)), Some(2));
    assert!(!inputs.left_out(Path::new("02.flac")));
    assert_eq!(bugs.reports(), Vec::new());
}
