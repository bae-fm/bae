use super::*;

#[test]
fn catalog_links_preserve_the_known_entity_kind() {
    use bae_catalogs::catalog::Catalog;
    use bae_catalogs::records::{MetadataRef, ReleaseRecord};
    for (catalog, key, album_url, release_url) in [
        (
            Catalog::MusicBrainz,
            "entity-1",
            "https://musicbrainz.org/release-group/entity-1",
            "https://musicbrainz.org/release/entity-1",
        ),
        (
            Catalog::Discogs,
            "42",
            "https://www.discogs.com/master/42",
            "https://www.discogs.com/release/42",
        ),
    ] {
        let identity = MetadataRef::new(catalog, key).unwrap();
        let album = BridgeReleaseRecord::from_core(ReleaseRecord::album(&identity));
        let pressing = BridgeReleaseRecord::from_core(ReleaseRecord::new(&identity, None).unwrap());
        assert_eq!(album.url.as_str(), album_url);
        assert_eq!(pressing.url.as_str(), release_url);
        assert_eq!(album.catalog, pressing.catalog);
    }
}
