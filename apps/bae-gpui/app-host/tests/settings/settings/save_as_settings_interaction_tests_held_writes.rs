//! What the person does in a format's sheet while a write of theirs runs, and after it
//! returns.

use bae_gpui_bae_kit::{
    BridgeError, BridgeSaveBitDepth, BridgeSaveCodec, BridgeSaveFormat, BridgeSavePreset,
    BridgeSaveQuality,
};
use bae_gpui_fake_core::{FakeLibrary, FakeStoredSettings};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::save_as_settings_interaction_tests::{
    answer_wav, flac, mp3, open_format, quality_change, renaming, sixteen_bits, two_formats,
    type_name, wav, words_in,
};
use super::Settings;

#[gpui::test]
async fn choosing_the_first_format_again_while_its_change_runs_writes_it(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        answer_wav(stored, "WAV");
        let mut formats = stored.formats.lock().unwrap();
        formats.set(("flac".into(), BridgeSaveFormat::Flac), vec![Ok(flac())]);
    });
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_format");
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks WAV");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("up");
    settings.app.settle().expect("the menu marks FLAC");

    let budget =
        WorkBudget::discrete("choosing_the_first_format_again_while_its_change_runs_writes_it")
            .allow_draws(7, "the key, the chosen format, and each write's answers");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        // The second change waits for the first.
        assert_eq!(line.call_count("change_save_preset_format"), 1);
        line.release("change_save_preset_format");
    });

    let formats = settings.writes("change_save_preset_format");
    assert_eq!(formats, ["flac, Wav, 0", "flac, Flac, 0"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "FLAC");
    settings.finish();
}

#[gpui::test]
async fn choosing_the_first_rate_again_while_its_change_runs_writes_it(_cx: &mut TestAppContext) {
    let mut settings = open_format(two_formats(), "save-format-mp3").await;
    settings.read_aloud();
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_quality");
    // From 320 kbps to 192, three lines up.
    settings.window.click("save-format-bitrate");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("up up up");
    settings.app.settle().expect("the menu marks 192 kbps");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    settings.window.click("save-format-bitrate");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down down down");
    settings.app.settle().expect("the menu marks 320 kbps");

    let budget =
        WorkBudget::discrete("choosing_the_first_rate_again_while_its_change_runs_writes_it")
            .allow_draws(7, "the key, the chosen rate, and each write's answers");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        // The second change waits for the first.
        assert_eq!(line.call_count("change_save_preset_quality"), 1);
        line.release("change_save_preset_quality");
    });

    let rates = [192, 320]
        .map(|bitrate_kbps| quality_change("mp3", BridgeSaveQuality::BitrateKbps { bitrate_kbps }));
    assert_eq!(settings.writes("change_save_preset_quality"), rates);
    assert_eq!(settings.node("ComboBox", "Bitrate")["aria"]["value"], "320 kbps");
    settings.finish();
}

#[gpui::test]
async fn a_name_typed_back_while_a_rename_runs_is_written(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    let line = settings.app.host.line.clone();
    line.hold("rename_save_preset");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    type_name(&mut settings, "FLAC");

    let budget = WorkBudget::discrete("a_name_typed_back_while_a_rename_runs_is_written")
        .allow_draws(5, "the key, and each write's new name in the row and its return");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        // The second name waits for core's answer to the first.
        assert_eq!(line.call_count("rename_save_preset"), 1);
        line.release("rename_save_preset");
    });

    let renames = [renaming("flac", "Car FLAC"), renaming("flac", "FLAC")];
    assert_eq!(settings.writes("rename_save_preset"), renames);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "FLAC");
    let row = words_in(&mut settings, "save-format-flac");
    assert!(row.contains(&"FLAC".to_string()), "{row:?}");
    settings.finish();
}

#[gpui::test]
async fn a_taken_name_typed_while_a_rename_runs_stays_in_its_field(_cx: &mut TestAppContext) {
    let mut settings = open_format(two_formats(), "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    let line = settings.app.host.line.clone();
    line.hold("rename_save_preset");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    type_name(&mut settings, "MP3");

    let budget = WorkBudget::discrete("a_taken_name_typed_while_a_rename_runs_stays_in_its_field")
        .allow_draws(5, "the key, the first name's new row and return, and the second's refusal");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        line.release("rename_save_preset");
    });

    assert_eq!(settings.writes("rename_save_preset").len(), 2);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "MP3");
    assert!(settings.texts().contains(&"Another format has this name.".to_string()));
    settings.finish();
}

/// The FLAC sheet with its name "Car FLAC" sent and core's answer held.
async fn send_a_name_and_hold(library: FakeLibrary) -> Settings {
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    settings.app.host.line.hold("rename_save_preset");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    settings
}

#[gpui::test]
async fn a_name_sent_while_a_rename_runs_is_written_after_the_window_closes(
    _cx: &mut TestAppContext,
) {
    let mut settings = send_a_name_and_hold(FakeLibrary::new("library-1")).await;
    type_name(&mut settings, "Car");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    let line = settings.app.host.line.clone();

    let budget =
        WorkBudget::discrete("a_name_sent_while_a_rename_runs_is_written_after_the_window_closes");
    settings.interaction(budget, |window| {
        // The sheet covers the title bar's close button, so the desktop closes the window.
        assert!(window.visual.simulate_close(), "the window closes");
        window.visual.update(|window, _| window.remove_window());
        window.visual.run_until_parked();
        line.release("rename_save_preset");
    });

    let renames = [renaming("flac", "Car FLAC"), renaming("flac", "Car")];
    assert_eq!(settings.writes("rename_save_preset"), renames);
    settings.finish();
}

#[gpui::test]
async fn a_read_of_the_older_name_leaves_the_typed_name_in_its_field(_cx: &mut TestAppContext) {
    let mut settings = send_a_name_and_hold(FakeLibrary::new("library-1")).await;
    type_name(&mut settings, "FLAC");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    let line = settings.app.host.line.clone();

    let budget =
        WorkBudget::discrete("a_read_of_the_older_name_leaves_the_typed_name_in_its_field")
            .allow_draws(6, "the older name's row, the key, and each write's answers");
    settings.interaction(budget, |window| {
        // Core stores the first name, and its reads arrive before that write returns.
        line.release("rename_save_preset");
        line.hand_on("rename_save_preset");
        window.visual.run_until_parked();
        while line.hand_on("subscribe_save_preset") || line.hand_on("subscribe_saving") {
            window.visual.run_until_parked();
        }
        // The pane's row shows that the read has arrived.
        assert!(window.painted_texts().iter().any(|(words, _)| words == "Car FLAC"));
        assert_eq!(window.accessible_node("TextInput", "Name")["aria"]["value"], "FLAC");
        window.shortcut("enter");
    });

    let renames = [renaming("flac", "Car FLAC"), renaming("flac", "FLAC")];
    assert_eq!(settings.writes("rename_save_preset"), renames);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "FLAC");
    let row = words_in(&mut settings, "save-format-flac");
    assert!(row.contains(&"FLAC".to_string()), "{row:?}");
    settings.finish();
}

#[gpui::test]
async fn a_bit_depth_chosen_while_a_rename_waits_keeps_both(_cx: &mut TestAppContext) {
    let mut settings = send_a_name_and_hold(FakeLibrary::new("library-1")).await;
    type_name(&mut settings, "Car");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    settings.window.click("save-format-bit-depth");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks the line");
    let line = settings.app.host.line.clone();

    let budget = WorkBudget::discrete("a_bit_depth_chosen_while_a_rename_waits_keeps_both")
        .allow_draws(7, "the key, and each of three writes' new value and return");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        line.release("rename_save_preset");
    });

    let renames = [renaming("flac", "Car FLAC"), renaming("flac", "Car")];
    assert_eq!(settings.writes("rename_save_preset"), renames);
    let written = settings.writes("change_save_preset_quality");
    assert_eq!(written, [quality_change("flac", sixteen_bits())]);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car");
    assert_eq!(settings.node("ComboBox", "Bit depth")["aria"]["value"], "16-bit");
    settings.finish();
}

#[gpui::test]
async fn a_name_typed_while_a_bit_depth_waits_keeps_both(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    settings.read_aloud();
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_quality");
    settings.window.click("save-format-bit-depth");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks the line");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    type_name(&mut settings, "Car FLAC");

    let budget = WorkBudget::discrete("a_name_typed_while_a_bit_depth_waits_keeps_both")
        .allow_draws(7, "the key, and each write's new value and return");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        assert_eq!(line.call_count("rename_save_preset"), 0);
        line.release("change_save_preset_quality");
    });

    let written = settings.writes("change_save_preset_quality");
    assert_eq!(written, [quality_change("flac", sixteen_bits())]);
    assert_eq!(settings.writes("rename_save_preset"), [renaming("flac", "Car FLAC")]);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
    assert_eq!(settings.node("ComboBox", "Bit depth")["aria"]["value"], "16-bit");
    settings.finish();
}

#[gpui::test]
async fn a_name_typed_while_a_codec_waits_keeps_both(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored| answer_wav(stored, "WAV"));
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_format");
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks WAV");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    type_name(&mut settings, "Car");

    let budget = WorkBudget::discrete("a_name_typed_while_a_codec_waits_keeps_both")
        .allow_draws(7, "the key, and each write's new value and return");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        assert_eq!(line.call_count("rename_save_preset"), 0);
        line.release("change_save_preset_format");
    });

    assert_eq!(settings.writes("change_save_preset_format"), ["flac, Wav, 0"]);
    assert_eq!(settings.writes("rename_save_preset"), [renaming("flac", "Car")]);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car");
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    settings.finish();
}

#[gpui::test]
async fn a_codec_chosen_while_a_bit_depth_waits_keeps_both(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        let codec = BridgeSaveCodec::Wav { bit_depth: BridgeSaveBitDepth::Bits16 };
        let changed = BridgeSavePreset { codec, ..wav("WAV") };
        let mut formats = stored.formats.lock().unwrap();
        formats.set(("flac".into(), BridgeSaveFormat::Wav), vec![Ok(changed)]);
    });
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_quality");
    settings.window.click("save-format-bit-depth");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks the line");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks WAV");

    let budget = WorkBudget::discrete("a_codec_chosen_while_a_bit_depth_waits_keeps_both")
        .allow_draws(7, "the key, and each write's new value and return");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        assert_eq!(line.call_count("change_save_preset_format"), 0);
        line.release("change_save_preset_quality");
    });

    let written = settings.writes("change_save_preset_quality");
    assert_eq!(written, [quality_change("flac", sixteen_bits())]);
    assert_eq!(settings.writes("change_save_preset_format"), ["flac, Wav, 0"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("ComboBox", "Bit depth")["aria"]["value"], "16-bit");
    settings.finish();
}

#[gpui::test]
async fn a_quality_chosen_while_a_format_waits_keeps_the_format(_cx: &mut TestAppContext) {
    let mut library = two_formats();
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        let codec = BridgeSaveCodec::Aac { bitrate_kbps: 320 };
        let aac = BridgeSavePreset { name: "AAC".into(), codec, ..mp3() };
        let mut formats = stored.formats.lock().unwrap();
        formats.set(("mp3".into(), BridgeSaveFormat::Aac), vec![Ok(aac)]);
    });
    let mut settings = open_format(library, "save-format-mp3").await;
    settings.read_aloud();
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks AAC");
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_format");

    let budget = WorkBudget::discrete("a_quality_chosen_while_a_format_waits_keeps_the_format")
        .allow_draws(
            7,
            "the chosen format, the press, its release, the new format, name and free row",
        );
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        // A menu that the press opened would take the line above the chosen one.
        window.click("save-format-bitrate");
        window.visual.run_until_parked();
        window.shortcut("up");
        window.visual.run_until_parked();
        window.shortcut("space");
        window.visual.run_until_parked();
        line.release("change_save_preset_format");
    });

    // The row still has the focus, and Space presses it. Nothing reads the window first: starting
    // the accessibility tree again would draw the sheet by itself.
    settings.window.press_space();
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("up");
    settings.app.settle().expect("the menu marks the line");
    assert_eq!(settings.writes("change_save_preset_quality"), Vec::<String>::new());
    let budget = WorkBudget::discrete("a_quality_chosen_while_a_format_waits_keeps_the_format")
        .allow_draws(3, "the key, the chosen rate and core's answer");
    settings.interaction(budget, |window| window.shortcut("enter"));

    let lower = BridgeSaveQuality::BitrateKbps { bitrate_kbps: 256 };
    assert_eq!(settings.writes("change_save_preset_quality"), [quality_change("mp3", lower)]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "AAC");
    assert_eq!(settings.node("ComboBox", "Bitrate")["aria"]["value"], "256 kbps");
    settings.finish();
}

#[gpui::test]
async fn a_format_picked_back_while_it_waits_holds_the_quality(_cx: &mut TestAppContext) {
    let mut library = two_formats();
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        let codec = BridgeSaveCodec::Aac { bitrate_kbps: 320 };
        let aac = BridgeSavePreset { name: "AAC".into(), codec, ..mp3() };
        let mut formats = stored.formats.lock().unwrap();
        formats.set(("mp3".into(), BridgeSaveFormat::Aac), vec![Ok(aac)]);
        formats.set(("mp3".into(), BridgeSaveFormat::Mp3), vec![Ok(mp3())]);
    });
    let mut settings = open_format(library, "save-format-mp3").await;
    settings.read_aloud();
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_format");
    for keys in ["down", "up"] {
        settings.window.click("save-format-format");
        settings.app.cx.run_until_parked();
        settings.window.shortcut(keys);
        settings.window.shortcut("enter");
        settings.app.cx.run_until_parked();
    }

    let budget = WorkBudget::discrete("a_format_picked_back_while_it_waits_holds_the_quality")
        .allow_draws(8, "the press, its release, each format and its name, and the free row");
    settings.interaction(budget, |window| {
        // A menu that the press opened would take the line above the chosen one.
        window.click("save-format-bitrate");
        window.visual.run_until_parked();
        window.shortcut("up");
        window.visual.run_until_parked();
        window.shortcut("space");
        window.visual.run_until_parked();
        line.release("change_save_preset_format");
    });

    let formats = settings.writes("change_save_preset_format");
    assert_eq!(formats, ["mp3, Aac, 0", "mp3, Mp3, 0"]);
    assert_eq!(settings.writes("change_save_preset_quality"), Vec::<String>::new());
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "MP3");
    assert_eq!(settings.node("ComboBox", "Bitrate")["aria"]["value"], "320 kbps");
    settings.finish();
}

#[gpui::test]
async fn a_codec_changed_elsewhere_while_a_bitrate_waits_shows_its_bit_depth(
    _cx: &mut TestAppContext,
) {
    let mut library = two_formats();
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        let codec = BridgeSaveCodec::Wav { bit_depth: BridgeSaveBitDepth::SameAsSource };
        let wav = BridgeSavePreset { codec, ..mp3() };
        let mut formats = stored.formats.lock().unwrap();
        formats.set(("mp3".into(), BridgeSaveFormat::Wav), vec![Ok(wav)]);
    });
    let mut settings = open_format(library, "save-format-mp3").await;
    let line = settings.app.host.line.clone();
    line.hold("change_save_preset_quality");
    settings.window.click("save-format-bitrate");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("up");
    settings.app.settle().expect("the menu marks the line");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    let elsewhere = settings.app.host.opened_settings();
    let executor = settings.app.cx.foreground_executor().clone();

    let budget =
        WorkBudget::discrete("a_codec_changed_elsewhere_while_a_bitrate_waits_shows_its_bit_depth")
            .allow_draws(2, "the list's row and the sheet's rows of the new codec");
    settings.interaction(budget, |window| {
        executor
            .spawn(async move {
                let format = BridgeSaveFormat::Wav;
                let changed =
                    elsewhere.stored.change_save_preset_format("mp3".into(), format, "0".into());
                changed.await.expect("the other change is stored");
            })
            .detach();
        window.visual.run_until_parked();
        line.hand_on("change_save_preset_format");
        window.visual.run_until_parked();
        while line.hand_on("subscribe_save_preset") {
            window.visual.run_until_parked();
        }
    });

    assert_eq!(settings.node("ComboBox", "Bit depth")["aria"]["value"], "Same as source");
    line.release("change_save_preset_quality");
    settings.app.settle().expect("core refuses the bitrate");
    settings.finish();
}

#[gpui::test]
async fn a_name_changed_elsewhere_while_a_rename_runs_shows_once_it_returns(
    _cx: &mut TestAppContext,
) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        let travel = BridgeSavePreset { name: "Travel".into(), ..flac() };
        let mut formats = stored.formats.lock().unwrap();
        formats.set(("flac".into(), BridgeSaveFormat::Wav), vec![Ok(travel)]);
    });
    let mut settings = send_a_name_and_hold(library).await;
    let line = settings.app.host.line.clone();
    let elsewhere = settings.app.host.opened_settings();
    let executor = settings.app.cx.foreground_executor().clone();

    let budget =
        WorkBudget::discrete("a_name_changed_elsewhere_while_a_rename_runs_shows_once_it_returns")
            .allow_draws(5, "each name's row, the write's return and the stored name in the field");
    settings.interaction(budget, |window| {
        line.release("rename_save_preset");
        line.hand_on("rename_save_preset");
        window.visual.run_until_parked();
        // The other change reaches the sheet's read before core answers the rename.
        executor
            .spawn(async move {
                let format = BridgeSaveFormat::Wav;
                let changed =
                    elsewhere.stored.change_save_preset_format("flac".into(), format, "0".into());
                changed.await.expect("the other change is stored");
            })
            .detach();
        window.visual.run_until_parked();
        line.hand_on("change_save_preset_format");
        window.visual.run_until_parked();
        while line.hand_on("subscribe_save_preset") {
            window.visual.run_until_parked();
        }
    });

    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Travel");
    settings.finish();
}

#[gpui::test]
async fn a_codec_chosen_while_a_rename_runs_waits_for_it(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored| answer_wav(stored, "Car FLAC"));
    let mut settings = send_a_name_and_hold(library).await;
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks WAV");
    let line = settings.app.host.line.clone();

    let budget = WorkBudget::discrete("a_codec_chosen_while_a_rename_runs_waits_for_it")
        .allow_draws(6, "the key, the chosen format, and each write's answers");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        assert_eq!(line.call_count("change_save_preset_format"), 0);
        line.release("rename_save_preset");
    });

    assert_eq!(settings.writes("change_save_preset_format"), ["flac, Wav, 0"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
    settings.finish();
}

#[gpui::test]
async fn return_sends_a_name_again_once_its_write_returned(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    settings.window.shortcut("enter");
    settings.app.settle().expect("the write returns");
    // Another writer puts the first name back.
    let elsewhere = settings.app.host.opened_settings();
    let executor = settings.app.cx.foreground_executor().clone();
    executor
        .spawn(async move {
            let changed = elsewhere.stored.rename_save_preset("flac".into(), "FLAC".into());
            changed.await.expect("the other change is stored");
        })
        .detach();
    settings.app.settle().expect("the field shows the other name");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "FLAC");
    type_name(&mut settings, "Car FLAC");

    let budget = WorkBudget::discrete("return_sends_a_name_again_once_its_write_returned")
        .allow_draws(4, "the key, the new name's row and the write's return");
    settings.interaction(budget, |window| window.shortcut("enter"));

    let renames = ["Car FLAC", "FLAC", "Car FLAC"].map(|name| renaming("flac", name));
    assert_eq!(settings.writes("rename_save_preset"), renames);
    settings.finish();
}

#[gpui::test]
async fn a_failed_name_stays_as_the_codec_changes(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored| answer_wav(stored, "WAV"));
    let mut settings = send_a_name_and_hold(library).await;
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks WAV");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    let line = settings.app.host.line.clone();
    line.refuse_next("rename_save_preset", BridgeError::config("The disk is full"));

    let budget = WorkBudget::discrete("a_failed_name_stays_as_the_codec_changes")
        .allow_draws(4, "the failure, its alert and the new codec");
    settings.interaction(budget, |_| line.release("rename_save_preset"));

    assert!(settings.window.alert_message().is_some());
    assert_eq!(settings.writes("rename_save_preset"), [renaming("flac", "Car FLAC")]);
    assert_eq!(settings.writes("change_save_preset_format"), ["flac, Wav, 0"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
    settings.finish();
}

#[gpui::test]
async fn choosing_a_codec_sends_a_failed_name_again(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored| answer_wav(stored, "Car FLAC"));
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    let line = &settings.app.host.line;
    line.refuse_next("rename_save_preset", BridgeError::config("The disk is full"));
    // Tab leaves the field, which sends the name, and closing the failure's alert returns the
    // focus to the control after the field.
    settings.window.shortcut("tab");
    settings.app.settle().expect("the failed write returns");
    settings.window.shortcut("enter");
    settings.app.settle().expect("the alert closes");

    let budget = WorkBudget::discrete("choosing_a_codec_sends_a_failed_name_again")
        .allow_draws(12, "the press, its release, the menu, its mark, and each write's answers");
    let calls = settings.calls_of(budget, |window| {
        window.click("save-format-format");
        window.visual.run_until_parked();
        window.shortcut("down");
        window.visual.run_until_parked();
        window.shortcut("enter");
    });

    let calls: Vec<_> = calls.iter().map(|call| (call.name.as_str(), &*call.arguments)).collect();
    let renamed = renaming("flac", "Car FLAC");
    let changed = ("change_save_preset_format", "flac, Wav, 0");
    assert_eq!(calls, [("rename_save_preset", renamed.as_str()), changed]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
    settings.finish();
}
