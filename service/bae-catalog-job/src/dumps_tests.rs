use super::*;

#[test]
fn the_newest_dump_with_every_file_the_build_reads_is_taken() {
    let listing = "discogs_20260101_CHECKSUM.txt discogs_20260101_releases.xml.gz \
                   discogs_20260101_masters.xml.gz discogs_20260101_artists.xml.gz \
                   discogs_20260201_CHECKSUM.txt discogs_20260201_releases.xml.gz \
                   discogs_20260201_masters.xml.gz discogs_20260201_artists.xml.gz \
                   discogs_20260301_CHECKSUM.txt discogs_20260301_releases.xml.gz \
                   discogs_20260301_masters.xml.gz";
    assert_eq!(newest_listed(listing), Some("20260201".to_string()));
}

#[test]
fn a_checksum_is_read_of_the_file_it_names() {
    // MusicBrainz marks each name with a star.
    let sums = "aa *mbdump-editor.tar.bz2\nbb *mbdump.tar.bz2\n";
    assert_eq!(checksum(sums, "mbdump.tar.bz2").ok(), Some("bb".to_string()));
    assert!(checksum(sums, "mbdump-edit.tar.bz2").is_err());
}
