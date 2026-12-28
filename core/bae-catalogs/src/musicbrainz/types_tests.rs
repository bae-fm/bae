use super::*;

fn label_info(name: Option<&str>, catalog_number: Option<&str>) -> MbLabelInfo {
    MbLabelInfo {
        label: Some(MbLabel { id: None, name: name.map(str::to_string) }),
        catalog_number: catalog_number.map(str::to_string),
    }
}

fn stated(name: Option<&str>, catalog_number: Option<&str>) -> bae_types::pressing::ReleaseLabel {
    bae_types::pressing::ReleaseLabel::new(
        name.map(str::to_string),
        catalog_number.map(str::to_string),
    )
    .expect("a stated label")
}

#[test]
fn release_labels_keeps_every_label_info_in_order() {
    let labels = release_labels(&[
        label_info(Some("Label A"), Some("AB 100")),
        label_info(Some("Label B"), Some("CL 719")),
        label_info(None, Some("XY 3")),
        label_info(Some("Label C"), None),
    ]);
    assert_eq!(
        labels,
        vec![
            stated(Some("Label A"), Some("AB 100")),
            stated(Some("Label B"), Some("CL 719")),
            stated(None, Some("XY 3")),
            stated(Some("Label C"), None),
        ]
    );
}

/// A label keeps MusicBrainz's id for it.
#[test]
fn release_labels_keeps_each_labels_id() {
    let info: MbLabelInfo = serde_json::from_value(serde_json::json!({
        "catalog-number": "AB 100",
        "label": {"id": "label-mbid", "name": "Label A"}
    }))
    .unwrap();
    assert_eq!(
        release_labels(&[info]),
        vec![stated(Some("Label A"), Some("AB 100")).with_ids(Some("label-mbid".to_string()), None)]
    );
}

/// MusicBrainz writes a label with no catalog number as `[none]`, and its
/// data holds other spellings too: each keeps the label's name and no number.
#[test]
fn release_labels_reads_a_none_placeholder_as_no_number() {
    for placeholder in ["[none]", "none", "None", "[None]", "(none)", "[none"] {
        assert_eq!(
            release_labels(&[label_info(Some("Label A"), Some(placeholder))]),
            vec![stated(Some("Label A"), None)],
            "{placeholder}"
        );
        assert!(release_labels(&[label_info(None, Some(placeholder))]).is_empty());
    }
}

#[test]
fn release_labels_leaves_out_empty_and_repeated_entries() {
    assert!(release_labels(&[]).is_empty());
    assert_eq!(
        release_labels(&[
            MbLabelInfo { label: None, catalog_number: None },
            label_info(Some("Label A"), Some("AB 100")),
            label_info(Some("Label A"), Some("AB 100")),
        ]),
        vec![stated(Some("Label A"), Some("AB 100"))]
    );
}
