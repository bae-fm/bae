use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};
use bae_gpui_bae_kit::BridgeLookupStep;

use crate::SignalBadgeStyle;

mod sentence_label_names_each_lookup_step {
    use super::*;

    macro_rules! cases {
        ($($test:ident: $step:ident => $label:literal),+ $(,)?) => {
            $(
                #[test]
                fn $test() {
                    let locales = LocalePreferences {
                        languages: vec!["en-US".into()],
                        ..Default::default()
                    }
                    .resolve();
                    let strings =
                        Strings::new(locales, MessageBugs::new(|detail| panic!("{detail}")));
                    assert_eq!(BridgeLookupStep::$step.sentence_label(&strings), $label);
                }
            )+
        };
    }

    cases! {
        disc_id: DiscId => "Disc ID",
        barcode: Barcode => "barcode",
        catalog_number: Catalog => "catalog number",
        isrc: Isrc => "ISRC",
        title_search: TitleSearch => "title search",
        pressing_lookup: Pressing => "pressing lookup",
    }
}
