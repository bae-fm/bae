use super::*;

fn site(url: &str) -> LinkSite {
    PersonLink::parse(url).unwrap().site
}

#[test]
fn four_sites_open_at_once() {
    for (url, expected) in [
        ("https://en.wikipedia.org/wiki/Someone", LinkSite::Wikipedia),
        ("http://de.m.wikipedia.org/wiki/Someone", LinkSite::Wikipedia),
        ("https://www.wikidata.org/wiki/Q1", LinkSite::Wikidata),
        ("https://www.discogs.com/artist/1-Someone", LinkSite::Discogs),
        ("https://musicbrainz.org/artist/0000", LinkSite::MusicBrainz),
    ] {
        assert_eq!(site(url), expected, "{url}");
        assert!(expected.opens_at_once());
    }
}

#[test]
fn any_other_site_asks_first_and_names_its_host() {
    let other = site("https://Example.COM:8080/band?x=1#top");
    assert_eq!(other, LinkSite::Other("example.com".to_string()));
    assert!(!other.opens_at_once());
}

#[test]
fn a_host_that_only_ends_like_a_site_is_another_site() {
    assert_eq!(
        site("https://notwikipedia.org/wiki/x"),
        LinkSite::Other("notwikipedia.org".to_string())
    );
    assert_eq!(
        site("https://wikipedia.org.example.net/"),
        LinkSite::Other("wikipedia.org.example.net".to_string())
    );
}

#[test]
fn a_link_is_a_web_address_with_a_host() {
    for refused in [
        "",
        "  ",
        "ftp://example.com/",
        "example.com",
        "https://",
        "https:///x",
        "javascript:alert(1)",
        "https://a b.com/",
    ] {
        assert!(PersonLink::parse(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn the_link_keeps_the_address_as_typed_but_trimmed() {
    assert_eq!(
        PersonLink::parse("  https://example.com/A  ").unwrap().url,
        "https://example.com/A"
    );
}
