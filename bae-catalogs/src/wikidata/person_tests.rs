use super::*;

/// One item as `Special:EntityData` answers: its image claim, and its
/// sitelinks on Wikipedias, other Wikimedia projects and a Commons page.
const PERSON_DOCUMENT: &str = r#"{
  "entities": {
    "Q42": {
      "type": "item",
      "id": "Q42",
      "claims": {
        "P18": [
          { "mainsnak": { "snaktype": "value", "property": "P18",
              "datavalue": { "value": "Test Picture.jpg", "type": "string" },
              "datatype": "commonsMedia" },
            "type": "statement", "rank": "normal" }
        ]
      },
      "sitelinks": {
        "enwiki": { "site": "enwiki", "title": "Test Person", "badges": [] },
        "dewiki": { "site": "dewiki", "title": "Testperson", "badges": [] },
        "zh_yuewiki": { "site": "zh_yuewiki", "title": "Yue Title", "badges": [] },
        "enwikiquote": { "site": "enwikiquote", "title": "Test Person", "badges": [] },
        "commonswiki": { "site": "commonswiki", "title": "Category:Test Person", "badges": [] },
        "wikidatawiki": { "site": "wikidatawiki", "title": "Q42", "badges": [] }
      }
    }
  }
}"#;

/// A person's item gives the title of its page on each Wikipedia, under the
/// language's tag, and the Commons file its image claim names; the other
/// Wikimedia projects are no Wikipedia.
#[test]
fn a_person_item_gives_its_wikipedia_pages_and_image() {
    let person = parse_person_entity(PERSON_DOCUMENT).unwrap();

    assert_eq!(person.item, "Q42");
    assert_eq!(person.image.as_deref(), Some("Test Picture.jpg"));
    let pages: Vec<_> = person
        .wikipedia_pages
        .iter()
        .map(|(language, title)| (language.as_str(), title.as_str()))
        .collect();
    assert_eq!(pages, [("de", "Testperson"), ("en", "Test Person"), ("zh-yue", "Yue Title")]);
}

/// An item with no sitelinks and no image claim gives neither.
#[test]
fn an_item_with_neither_gives_neither() {
    let person =
        parse_person_entity(r#"{"entities":{"Q1":{"type":"item","id":"Q1","claims":{}}}}"#)
            .unwrap();

    assert_eq!(person.image, None);
    assert!(person.wikipedia_pages.is_empty());
}

/// A document that is no entity document is refused.
#[test]
fn a_document_naming_no_item_is_refused() {
    assert!(parse_person_entity(r#"{"entities":{}}"#).is_err());
}
