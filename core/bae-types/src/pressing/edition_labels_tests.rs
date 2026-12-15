use super::*;

fn label(name: Option<&str>, number: Option<&str>) -> ReleaseLabel {
    ReleaseLabel::of(name, number)
}

fn entry(name: Option<&str>, numbers: &[&str]) -> EditionLabel {
    EditionLabel {
        name: name.map(str::to_string),
        catalog_numbers: numbers.iter().map(|number| number.to_string()).collect(),
    }
}

/// Each label is followed by its own number.
#[test]
fn each_label_has_its_own_numbers() {
    let labels =
        [label(Some("Harbor Records"), Some("HR-1042")), label(Some("Tidewater"), Some("TW-7"))];
    assert_eq!(
        edition_labels(&labels),
        vec![entry(Some("Harbor Records"), &["HR-1042"]), entry(Some("Tidewater"), &["TW-7"])]
    );
}

/// Two labels stating one number each print it.
#[test]
fn labels_stating_one_number_each_print_it() {
    let labels =
        [label(Some("Harbor Records"), Some("AB-100")), label(Some("Tidewater"), Some("AB 100"))];
    assert_eq!(
        edition_labels(&labels),
        vec![entry(Some("Harbor Records"), &["AB-100"]), entry(Some("Tidewater"), &["AB 100"])]
    );
}

/// A name stated with several numbers shows once, at its first place, with
/// every number, none twice.
#[test]
fn a_label_with_several_numbers_shows_once() {
    let labels = [
        label(Some("Harbor Records"), Some("HR-1")),
        label(Some("Tidewater"), Some("TW-7")),
        label(Some("harbor records"), Some("HR-2")),
        label(Some("Harbor Records"), Some("HR 1")),
        label(Some("Harbor Records"), None),
    ];
    assert_eq!(
        edition_labels(&labels),
        vec![entry(Some("Harbor Records"), &["HR-1", "HR-2"]), entry(Some("Tidewater"), &["TW-7"])]
    );
}

/// A number with no label stands alone, and a label with no number shows its
/// name alone.
#[test]
fn a_number_without_a_label_stands_alone() {
    let labels = [label(None, Some("HR-9")), label(Some("Harbor Records"), None)];
    assert_eq!(
        edition_labels(&labels),
        vec![entry(None, &["HR-9"]), entry(Some("Harbor Records"), &[])]
    );
}
