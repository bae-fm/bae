use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};
use bae_gpui_bae_kit::BridgeLookupStep;

use crate::SignalBadgeStyle;

#[test]
fn sentence_label_names_each_lookup_step() {
    let locales =
        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }.resolve();
    let strings = Strings::new(locales, MessageBugs::new(|detail| panic!("{detail}")));
    let steps = [
        (BridgeLookupStep::DiscId, "Disc ID"),
        (BridgeLookupStep::Barcode, "barcode"),
        (BridgeLookupStep::Catalog, "catalog number"),
        (BridgeLookupStep::Isrc, "ISRC"),
        (BridgeLookupStep::TitleSearch, "title search"),
        (BridgeLookupStep::Pressing, "pressing lookup"),
    ];
    for (step, label) in steps {
        assert_eq!(step.sentence_label(&strings), label, "{step:?}");
    }
}
