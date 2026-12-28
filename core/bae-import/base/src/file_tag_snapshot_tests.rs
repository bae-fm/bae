use super::*;
use crate::file_tag_reader::FileTagRead;
use bae_util::test_files::TestFolder;
use std::path::Path;

#[derive(Default)]
struct CountingReader(std::sync::atomic::AtomicUsize);

impl FileTagReader for CountingReader {
    fn read(
        &self,
        _path: &Path,
        _place: coven::LeasePlace,
    ) -> Result<FileTagRead, crate::file_tag_reader::TagReadFailure> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(FileTagRead {
            tags: FileTags {
                title: Some("Track Alpha".to_string()),
                track_artists: vec!["Artist Alpha".to_string()],
                album_title: Some("Album Alpha".to_string()),
                album_artists: vec!["Artist Alpha".to_string()],
                years: vec![2001],
                numbers: crate::track_numbers::TrackNumbers { disc: None, track: Some(1) },
                ..FileTags::untagged()
            },
            delivery: DeliveryTags::default(),
            pictures: Vec::new(),
        })
    }
}

#[test]
fn extraction_reads_every_file_before_returning_one_snapshot() {
    let dir = TestFolder::new();
    let paths = [dir.path().join("01.flac"), dir.path().join("02.flac")];
    for path in &paths {
        dir.write(path, b"audio");
    }
    let files = paths
        .iter()
        .enumerate()
        .map(|(index, path)| ScannedFile::new(path.clone(), format!("{:02}.flac", index + 1), 5, 1))
        .collect::<Vec<_>>();
    let reader = CountingReader::default();

    let snapshot = extract_file_tag_snapshot(
        &files,
        8,
        2,
        &reader,
        &bae_util::test_files::lease(),
        &Default::default(),
    )
    .unwrap();

    assert_eq!(snapshot.files.len(), 2);
    assert_eq!(reader.0.load(std::sync::atomic::Ordering::Relaxed), 2);
    assert_eq!(
        snapshot.files.iter().map(|fact| &fact.observation).collect::<Vec<_>>(),
        observe_audio_files(&files, &Default::default()).unwrap().iter().collect::<Vec<_>>()
    );
}

#[test]
fn extraction_refuses_a_file_whose_scanned_size_changed() {
    let dir = TestFolder::new();
    let path = dir.write("01.flac", b"changed");
    let file = ScannedFile::new(path, "01.flac".to_string(), 5, 1);
    let reader = CountingReader::default();

    let error = extract_file_tag_snapshot(
        &[file],
        1,
        0,
        &reader,
        &bae_util::test_files::lease(),
        &Default::default(),
    )
    .unwrap_err();

    assert!(matches!(error, ImportError::FileTags { detail } if detail.contains("changed after")));
    assert_eq!(reader.0.load(std::sync::atomic::Ordering::Relaxed), 0);
}

/// For identification, a file whose read fails gives no reading, and every
/// other file's tags are read.
#[test]
fn identification_leaves_out_a_file_whose_tags_cannot_be_read() {
    let dir = TestFolder::new();
    let changed = ScannedFile::new(dir.write("01.flac", b"changed"), "01.flac".to_string(), 5, 1);
    let read = ScannedFile::new(dir.write("02.flac", b"audio"), "02.flac".to_string(), 5, 1);
    let (inputs, bugs) = crate::left_out::reporting_inputs();

    let files = read_delivered_file_tags(
        &[changed, read],
        &CountingReader::default(),
        &bae_util::test_files::lease(),
        &inputs,
    );

    let read: Vec<(&str, Option<&str>)> = files
        .iter()
        .map(|file| {
            (file.fact.observation.relative_path.as_str(), file.fact.tags.stated().title.as_deref())
        })
        .collect();
    assert_eq!(read, vec![("02.flac", Some("Track Alpha"))]);
    assert_eq!(bugs.reports()[0].0, "identify: audio tags");
    assert_eq!(
        crate::left_out::report_fields(&bugs),
        [[("kind", "TagFileError::Changed".to_string()), ("file_format", "flac".to_string()),]]
    );
}
