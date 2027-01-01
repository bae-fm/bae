use super::*;
use crate::file_tag_reader::{FileTagRead, TagSource};
use bae_util::test_files::TestFolder;
use std::path::Path;

/// A reader for a file that is refused before it is read.
struct UnreadReader;

impl FileTagReader for UnreadReader {
    fn read(
        &self,
        path: &Path,
        _source: &mut dyn TagSource,
    ) -> Result<FileTagRead, TagReadFailure> {
        panic!("{} was read", path.display())
    }
}

#[test]
fn a_read_refuses_a_file_whose_scanned_size_changed() {
    let dir = TestFolder::new();
    let path = dir.write("01.flac", b"changed");
    let file = ScannedFile::new(path, "01.flac".to_string(), 5, 1);

    let error =
        read_observed(&file, &UnreadReader, bae_util::test_files::place()).map(|_| ()).unwrap_err();

    assert!(
        matches!(&error, TagFileError::Changed(detail) if detail.contains("changed after")),
        "{error:?}"
    );
}
