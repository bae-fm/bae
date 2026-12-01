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

/// The other sites the boards name are told by host, and a link to one asks
/// first.
#[test]
fn the_named_sites_ask_first() {
    for (url, expected) in [
        ("https://www.allmusic.com/artist/x-mn0000", LinkSite::AllMusic),
        ("https://someband.bandcamp.com/", LinkSite::Bandcamp),
        ("https://bandcamp.com/someone", LinkSite::Bandcamp),
        ("https://www.youtube.com/@someone", LinkSite::YouTube),
        ("https://music.youtube.com/channel/x", LinkSite::YouTube),
        ("https://youtu.be/x", LinkSite::YouTube),
        ("https://www.instagram.com/someone/", LinkSite::Instagram),
        ("https://soundcloud.com/someone", LinkSite::SoundCloud),
        ("https://www.facebook.com/someone", LinkSite::Facebook),
    ] {
        assert_eq!(site(url), expected, "{url}");
        assert!(!expected.opens_at_once());
    }
}

#[test]
fn any_other_address_is_a_website_that_asks_first() {
    let other = site("https://Example.COM:8080/band?x=1#top");
    assert_eq!(other, LinkSite::Website);
    assert!(!other.opens_at_once());
}

#[test]
fn a_host_that_only_ends_like_a_site_is_a_website() {
    assert_eq!(site("https://notwikipedia.org/wiki/x"), LinkSite::Website);
    assert_eq!(site("https://wikipedia.org.example.net/"), LinkSite::Website);
    assert_eq!(site("https://notyoutube.com/"), LinkSite::Website);
}

#[test]
fn a_link_is_a_web_address_with_a_host() {
    for refused in [
        "",
        "  ",
        "ftp://example.com/",
        "example.com",
        "https://",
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
