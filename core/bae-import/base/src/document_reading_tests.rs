use super::*;
use crate::left_out::reporting_inputs;
use bae_util::test_files::{place, read_fixture, TestFolder};

/// A rip log with a table of contents reads as its Disc ID.
#[test]
fn a_rip_log_reads_as_its_disc_id() {
    let path = crate::test_fixtures::fixtures_dir().join("logs/test_album.log");
    let (inputs, _bugs) = reporting_inputs();

    let reading = read(DocumentKind::RipLog, &path, place(), &inputs);

    let text = bae_util::text_encoding::decode_text(&read_fixture(&path)).text;
    let disc_id = discid_from_log_text(&text)
        .expect("the fixture log describes a disc")
        .expect("the fixture log holds a table of contents");
    assert_eq!(reading, Document::RipLog(Some(LogReading::DiscId(disc_id))));
}

/// A rip log with no table of contents states no disc, and its AccurateRip
/// line is kept, which alone proves a rip.
#[test]
fn a_rip_log_with_no_table_of_contents_keeps_its_accuraterip_line() {
    let folder = TestFolder::new();
    let path = folder.path().join("rip.log");
    folder.write(&path, "[AccurateRip ID: 00000001-00000002-00000003] found.\n");
    let (inputs, _bugs) = reporting_inputs();

    assert_eq!(
        read(DocumentKind::RipLog, &path, place(), &inputs),
        Document::RipLog(Some(LogReading::WithoutContents { accuraterip_found: true }))
    );
    assert!(inputs.all_read());
}

#[test]
fn a_report_says_whether_it_found_the_disc() {
    let folder = TestFolder::new();
    let path = folder.path().join("report.accurip");
    folder.write(&path, "[AccurateRip ID: 00000001-00000002-00000003] found.\n");
    let (inputs, _bugs) = reporting_inputs();

    assert_eq!(
        read(DocumentKind::AccurateRipReport, &path, place(), &inputs),
        Document::AccurateRipReport(Some(ReportReading::Report { found: true }))
    );
}

/// A text file gives its lines from its first 100 KB, without blank ones.
#[test]
fn a_text_file_reads_as_the_lines_of_its_first_part() {
    let folder = TestFolder::new();
    let path = folder.path().join("notes.txt");
    let mut text = "  Catalog LBL-1001  \n\n".to_string();
    text.push_str(&"x".repeat(100 * 1024));
    text.push_str("\nPast the cap\n");
    folder.write(&path, &text);
    let (inputs, _bugs) = reporting_inputs();

    let Document::Text(Some(TextReading::Lines(lines))) =
        read(DocumentKind::Text, &path, place(), &inputs)
    else {
        panic!("a text file reads as its lines")
    };

    assert_eq!(lines.first().map(String::as_str), Some("Catalog LBL-1001"));
    assert!(!lines.iter().any(|line| line == "Past the cap"));
}

/// A file that can't be read is left out as failed, so a later scan reads it
/// again.
#[test]
fn a_file_that_cannot_be_read_is_left_out_and_read_again_later() {
    let folder = TestFolder::new();
    let (inputs, bugs) = reporting_inputs();

    let reading = read(DocumentKind::Text, &folder.path().join("gone.txt"), place(), &inputs);

    assert_eq!(reading, Document::Text(Some(TextReading::LeftOut(Unread::Failed))));
    assert!(reading.read_failed());
    assert_eq!(bugs.reports()[0].0, "read inputs: text file");
}

/// A file over the size bae reads whole is no use, which is a fact of the
/// file: it isn't read again until it changes.
#[test]
fn a_rip_log_too_large_to_read_whole_is_no_use() {
    let folder = TestFolder::new();
    let path = folder.path().join("rip.log");
    folder.write(&path, vec![b'a'; 5 * 1024 * 1024 + 1]);
    let (inputs, _bugs) = reporting_inputs();

    let reading = read(DocumentKind::RipLog, &path, place(), &inputs);

    assert_eq!(reading, Document::RipLog(Some(LogReading::LeftOut(Unread::NoUse))));
    assert!(!reading.read_failed());
}

/// Matching takes nothing from a cue sheet's or a playlist's text, so neither
/// is read here.
#[test]
fn a_sheet_and_a_playlist_give_no_reading() {
    let folder = TestFolder::new();
    let (inputs, _bugs) = reporting_inputs();
    for kind in [DocumentKind::CueSheet, DocumentKind::Playlist] {
        assert_eq!(
            read(kind, &folder.path().join("gone"), place(), &inputs),
            Document::unread(kind)
        );
    }
    assert!(inputs.all_read());
}
