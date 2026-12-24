use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, UploadQueueWaitText},
    strings::DesktopTimeZone,
    BridgeCountLabel, BridgePausedBy, BridgeQueueWait, BridgeUploadQueueWait,
};

use crate::test_strings::{english, strings_in};

mod queue_messages_resolve_from_bae_kit_catalog {
    use super::*;

    macro_rules! locales {
        ($($test:ident: $locale:literal),+) => {
            $(
                #[test]
                fn $test() {
                    resolve_in($locale);
                }
            )+
        };
    }

    bae_gpui_bae_kit::shipped_locale_tests!(locales);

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
            .map(|wait| wait.text(&strings, Some(&DesktopTimeZone::UTC)))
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

mod window {
    use bae_gpui_work_budgets::WorkBudget;
    use gpui::{px, size, Modifiers, Pixels, TestAppContext};

    use crate::storage::window_stage::{answered, WindowStage};

    /// Press the row of `album` once, handing on the selection's answer of `selected`.
    fn press(stage: &mut WindowStage, album: &str, modifiers: Modifiers, selected: &[usize]) {
        let at = stage.point_of(album);
        let storage = stage.storage.clone();
        let budget = WorkBudget::discrete("Click a release")
            .allow_draws(4, "GPUI draws the press, the release and the selection");
        stage.window.counted(budget, |input| {
            WindowStage::press(input, at, modifiers, 1);
            input.visual.run_until_parked();
            storage.selection_read().owe(Ok(answered(selected)));
        });
    }

    /// Double-click the row of `album`, handing on the inspector's read of the release
    /// `opens` when that opens the inspector on it.
    fn double_click(stage: &mut WindowStage, album: &str, opens: Option<usize>) {
        let at = stage.point_of(album);
        let storage = stage.storage.clone();
        let budget = WorkBudget::discrete("Double-click a release")
            .allow_draws(4, "The inspector opens or closes beside the list");
        stage.window.counted(budget, |input| {
            WindowStage::press(input, at, Modifiers::none(), 2);
            input.visual.run_until_parked();
            if let Some(index) = opens {
                WindowStage::owe_inspector(&storage, index);
            }
        });
    }

    fn inspector_is_open(stage: &mut WindowStage) -> bool {
        stage.window.shows("storage-inspector-pane")
    }

    /// The top of the footer's count.
    fn footer_top(stage: &mut WindowStage) -> Pixels {
        let painted = stage.window.input.painted_texts();
        let footer = painted.iter().find(|(text, _)| text.starts_with("4 releases"));
        footer.expect("the footer counts the releases").1.top()
    }

    #[gpui::test]
    async fn selecting_release_without_transfer_keeps_available_height(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        stage.window.input.resize(size(px(700.), px(400.)));
        stage.window.app.settle().unwrap();
        let before = footer_top(&mut stage);

        press(&mut stage, "Album 04", Modifiers::none(), &[4]);

        assert_eq!(footer_top(&mut stage), before);
        stage.finish();
    }

    #[gpui::test]
    async fn selecting_release_does_not_present_transfer_inspector(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        let before = stage.bounds_of("Date added");

        press(&mut stage, "Album 01", Modifiers::none(), &[1]);

        assert_eq!(stage.bounds_of("Date added"), before);
        assert!(!inspector_is_open(&mut stage));
        stage.finish();
    }

    #[gpui::test]
    async fn release_list_uses_flat_table(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        stage.window.input.activate_accessibility();

        let tree = stage.window.input.tree();

        let nodes = tree["nodes"].as_object().unwrap().values();
        let roles: Vec<_> = nodes.filter_map(|node| node["aria"]["role"].as_str()).collect();
        assert!(roles.contains(&"Table"), "{roles:?}");
        assert!(!roles.contains(&"Tree") && !roles.contains(&"TreeItem"), "{roles:?}");
        stage.finish();
    }

    #[gpui::test]
    async fn table_uses_intentional_column_sizing(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        let (artist, size_heading) = (stage.bounds_of("Artist"), stage.bounds_of("Size"));
        let added = stage.bounds_of("Date added");

        stage.window.input.resize(size(px(1440.), px(900.)));
        stage.window.app.settle().unwrap();

        let spare = px(1440. - 1100.);
        assert_eq!(stage.bounds_of("Artist").left(), artist.left() + spare);
        let apart = stage.bounds_of("Date added").left() - stage.bounds_of("Size").left();
        assert_eq!(apart, added.left() - size_heading.left());
        stage.finish();
    }

    #[gpui::test]
    async fn clearing_selection_keeps_inspector_open(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        press(&mut stage, "Album 02", Modifiers::none(), &[2]);
        double_click(&mut stage, "Album 02", Some(2));
        assert!(inspector_is_open(&mut stage));

        press(&mut stage, "Album 02", Modifiers { control: true, ..Modifiers::none() }, &[]);

        assert!(inspector_is_open(&mut stage));
        stage.point_of("Select a release");
        stage.finish();
    }

    #[gpui::test]
    async fn double_clicking_release_toggles_inspector(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        press(&mut stage, "Album 01", Modifiers::none(), &[1]);

        double_click(&mut stage, "Album 01", Some(1));
        assert!(inspector_is_open(&mut stage));

        press(&mut stage, "Album 01", Modifiers::none(), &[1]);
        double_click(&mut stage, "Album 01", None);
        assert!(!inspector_is_open(&mut stage));
        stage.finish();
    }

    #[gpui::test]
    async fn second_double_click_closes_inspector_before_core_answers(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        let at = stage.point_of("Album 01");
        let storage = stage.storage.clone();
        let budget = WorkBudget::discrete("Double-click a release twice").allow_draws(
            12,
            "Four presses, their releases and the inspector's opening and closing",
        );
        stage.window.counted(budget, |input| {
            for click_count in [1, 2] {
                WindowStage::press(input, at, Modifiers::none(), click_count);
                input.visual.run_until_parked();
            }
            // The open inspector narrows the table, which may move the title.
            let texts = input.painted_texts();
            let title = texts.iter().find(|(text, _)| text == "Album 01");
            let at = title.expect("the list still shows the release").1.center();
            for click_count in [1, 2] {
                WindowStage::press(input, at, Modifiers::none(), click_count);
                input.visual.run_until_parked();
            }
            // Core answers about the selection only now.
            storage.selection_read().owe(Ok(answered(&[1])));
        });

        assert!(!inspector_is_open(&mut stage));
        stage.finish();
    }

    #[gpui::test]
    async fn release_context_menu_offers_inspect(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;

        stage.open_menu("Album 01", 1, 2);

        stage.point_of("Inspect");
        stage.finish();
    }
}
