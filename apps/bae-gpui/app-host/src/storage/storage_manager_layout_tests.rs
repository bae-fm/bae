use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, UploadQueueWaitText},
    strings::{shipped_locales, DesktopTimeZone},
    BridgeCountLabel, BridgePausedBy, BridgeQueueWait, BridgeUploadQueueWait,
};

use crate::test_strings::{english, strings_in};

mod queue_messages_resolve_from_bae_kit_catalog {
    use super::*;

    macro_rules! locales {
        ($($test:ident: $locale:literal),+ $(,)?) => {
            $(
                #[test]
                fn $test() {
                    resolve_in($locale);
                }
            )+

            #[test]
            fn covers_shipped_locales() {
                let mut tested = [$($locale),+];
                tested.sort_unstable();
                let mut shipped = shipped_locales().to_vec();
                shipped.sort_unstable();
                assert_eq!(tested.as_slice(), shipped.as_slice());
            }
        };
    }

    locales! {
        ar: "ar", bg: "bg", cs: "cs", da: "da", de: "de", el: "el", en: "en",
        es: "es", fi: "fi", fr: "fr", he: "he", hr: "hr", hu: "hu", it: "it",
        ja: "ja", ko: "ko", nb: "nb", nl: "nl", pl: "pl", pt_br: "pt-BR",
        pt_pt: "pt-PT", ro: "ro", sk: "sk", sv: "sv", tr: "tr", uk: "uk",
        zh_hans: "zh-Hans", zh_hant: "zh-Hant",
    }

    #[test]
    fn counts_the_uploads_in_english() {
        assert_eq!(english().count_label(&uploading()), "3 uploading");
    }

    fn uploading() -> BridgeCountLabel {
        BridgeCountLabel { key: "core.queue.uploading".into(), count: 3 }
    }

    /// A message that `language` lacks fails these strings as a bug.
    fn resolve_in(language: &str) {
        let strings = strings_in(language);
        let waits = [
            BridgeUploadQueueWait::Paused { by: BridgePausedBy::Person },
            BridgeUploadQueueWait::Offline,
            BridgeUploadQueueWait::Metered,
            BridgeUploadQueueWait::Retrying { at_ms: 0 },
        ];
        let words = waits
            .iter()
            .map(|wait| wait.text(&strings, &DesktopTimeZone::UTC))
            .chain([
                BridgeQueueWait::Paused.text(&strings),
                BridgeQueueWait::Offline.text(&strings),
            ])
            .chain([strings.count_label(&uploading()).into_owned()]);
        for word in words {
            assert!(!word.is_empty(), "{language}");
        }
    }
}
