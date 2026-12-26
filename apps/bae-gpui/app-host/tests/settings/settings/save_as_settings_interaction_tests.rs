use bae_gpui_app_host::component_window::takes_clicks;
use bae_gpui_bae_kit::{
    BridgeError, BridgeSaveBitDepth, BridgeSaveCodec, BridgeSaveFilenamePattern, BridgeSaveFormat,
    BridgeSaveNameNote, BridgeSaveNamePreviewPart, BridgeSavePreset,
};
use bae_gpui_fake_core::{FakeLibrary, FakeStoredSettings};
use bae_gpui_fixtures::settings::save_as::every_format;
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use super::Settings;

fn flac() -> BridgeSavePreset {
    BridgeSavePreset {
        id: "flac".into(),
        name: "FLAC".into(),
        codec: BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::SameAsSource },
    }
}

fn mp3() -> BridgeSavePreset {
    BridgeSavePreset {
        id: "mp3".into(),
        name: "MP3".into(),
        codec: BridgeSaveCodec::Mp3 { bitrate_kbps: 320 },
    }
}

/// A library with a FLAC and an MP3 format.
fn two_formats() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    let saving = &mut library.seed.as_mut().expect("the library has a seed").saving;
    saving.save_presets = vec![flac(), mp3()];
    saving.can_delete_save_preset = true;
    library
}

/// The Settings window of `library` on its Save as pane.
async fn open_pane(library: FakeLibrary) -> Settings {
    let mut settings = Settings::open(library).await;
    // A field tells its owner that it was left in the active window.
    settings.window.visual.update(|window, _| window.activate_window());
    settings.window.click("settings-pane-6");
    settings.app.settle().expect("the Save as pane shows");
    settings
}

/// The pane with the sheet of the format whose row is `row` open.
async fn open_format(library: FakeLibrary, row: &'static str) -> Settings {
    let mut settings = open_pane(library).await;
    settings.window.click(row);
    settings.app.settle().expect("the format's sheet reads the format");
    settings
}

/// Types `name` over the name field of the open sheet.
fn type_name(settings: &mut Settings, name: &str) {
    settings.window.click("save-format-name");
    settings.window.shortcut("ctrl-a");
    settings.window.type_text(name);
    settings.app.settle().expect("the field shows the name");
}

/// The words the window paints inside the element `id`.
fn words_in(settings: &mut Settings, id: &'static str) -> Vec<String> {
    let bounds = settings.window.visual.debug_bounds(id).expect("the window draws the element");
    let painted = settings.window.painted_texts().into_iter();
    let inside = painted.filter(|(_, at)| bounds.contains(&at.center()));
    inside.map(|(words, _)| words).collect()
}

fn replaced(preset: BridgeSavePreset) -> String {
    format!("{preset:?}")
}

macro_rules! extra_switch_test {
    ($name:ident, $id:literal, $label:literal, $call:literal) => {
        #[gpui::test]
        async fn $name(_cx: &mut TestAppContext) {
            let mut settings = open_pane(FakeLibrary::new("library-1")).await;
            // The extras are below the fold of the window's first height.
            settings.window.resize(size(px(690.), px(830.)));
            settings.app.settle().expect("the pane shows the extras");

            let budget = WorkBudget::discrete(stringify!($name))
                .allow_draws(3, "the press, the release and core's answer");
            settings.interaction(budget, |window| window.click($id));

            assert_eq!(settings.writes($call), ["false"]);
            assert_eq!(settings.node("Switch", $label)["aria"]["toggled"], "False");
            settings.finish();
        }
    };
}

extra_switch_test!(
    disabling_embedded_cover_clears_its_switch,
    "save-embed-cover",
    "Embed cover art",
    "set_save_embed_cover"
);
extra_switch_test!(
    disabling_cover_file_clears_its_switch,
    "save-cover-file",
    "Cover image in the folder",
    "set_save_cover_file"
);
extra_switch_test!(
    disabling_loudness_tags_clears_its_switch,
    "save-loudness-tags",
    "Loudness tags",
    "set_save_loudness_tags"
);

fn a_new_format() -> BridgeSavePreset {
    BridgeSavePreset { id: "flac-2".into(), name: "FLAC (2)".into(), codec: flac().codec }
}

#[gpui::test]
async fn adding_a_format_shows_its_editor(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        let mut new_presets = stored.new_presets.lock().unwrap();
        new_presets.set("0".into(), vec![Ok(a_new_format())]);
    });
    let mut settings = open_pane(library).await;
    settings.read_aloud();
    let line = settings.app.host.line.clone();

    let budget = WorkBudget::discrete("adding_a_format_shows_its_editor").allow_draws(
        6,
        "the press, the release, the write's answer, the new row, the sheet and its format",
    );
    settings.interaction(budget, |window| {
        window.click("save-format-add");
        window.visual.run_until_parked();
        // The write stores, the pane takes the new list and the write returns. Core does not
        // answer the read of the new format yet.
        for operation in ["add_new_save_preset", "subscribe_saving", "add_new_save_preset"] {
            assert!(line.hand_on(operation), "core owes no answer of {operation}");
            window.visual.run_until_parked();
        }
        assert!(window.visual.debug_bounds("save-format-format").is_none());
        assert!(window.visual.debug_bounds("save-format-done").is_some());
        assert_eq!(window.focused_aria()["label"], "Done");
    });

    assert_eq!(settings.writes("add_new_save_preset"), ["0"]);
    assert_eq!(settings.writes("subscribe_save_preset"), ["flac-2"]);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "FLAC (2)");
    assert_eq!(settings.chosen("Format"), "FLAC");
    settings.finish();
}

#[gpui::test]
async fn clicking_a_format_shows_its_settings(_cx: &mut TestAppContext) {
    let mut settings = open_pane(FakeLibrary::new("library-1")).await;

    let budget = WorkBudget::discrete("clicking_a_format_shows_its_settings")
        .allow_draws(4, "the press, the release, the sheet and its format");
    settings.interaction(budget, |window| window.click("save-format-flac"));

    assert_eq!(settings.writes("subscribe_save_preset"), ["flac"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "FLAC");
    assert_eq!(settings.node("ComboBox", "Bit depth")["aria"]["value"], "Same as source");
    settings.finish();
}

/// The FLAC format once it is changed to WAV, with `name`.
fn wav(name: &str) -> BridgeSavePreset {
    let codec = BridgeSaveCodec::Wav { bit_depth: BridgeSaveBitDepth::SameAsSource };
    BridgeSavePreset { id: "flac".into(), name: name.into(), codec }
}

/// Answers a change of the FLAC format to WAV, after which it has `name`.
fn answer_wav(stored: &FakeStoredSettings, name: &str) {
    let mut formats = stored.formats.lock().unwrap();
    formats.set(("flac".into(), BridgeSaveFormat::Wav), vec![Ok(wav(name))]);
}

#[gpui::test]
async fn choosing_wav_changes_the_codec_and_name(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    let saving = &mut library.seed.as_mut().expect("the library has a seed").saving;
    saving.last_save_preset = flac();
    saving.filename_pattern = file_name_preview(".flac");
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        answer_wav(stored, "WAV");
        let mut previews = stored.previews.lock().unwrap();
        previews.set(wav("WAV").codec, vec![Ok(file_name_preview(".wav"))]);
    });
    let mut settings = open_format(library, "save-format-flac").await;
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks WAV");

    let budget = WorkBudget::discrete("choosing_wav_changes_the_codec_and_name")
        .allow_draws(4, "the key, core's answer, the format and the name");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("change_save_preset_format"), ["flac, Wav, 0"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "WAV");
    let row = words_in(&mut settings, "save-format-flac");
    assert!(row.contains(&"WAV".to_string()), "{row:?}");
    let texts = settings.texts();
    assert!(texts.iter().any(|text| text.ends_with(".wav")), "{texts:?}");
    settings.finish();
}

/// Picks the line `keys` away from the chosen one in the open sheet's pop-up `id`.
async fn choose(settings: &mut Settings, id: &'static str, keys: &str, budget: WorkBudget) {
    settings.window.click(id);
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut(keys);
    settings.app.settle().expect("the menu marks the line");
    settings.interaction(budget, |window| window.shortcut("enter"));
}

#[gpui::test]
async fn choosing_sixteen_bits_shows_the_new_depth(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    let budget = WorkBudget::discrete("choosing_sixteen_bits_shows_the_new_depth")
        .allow_draws(3, "the key, the chosen depth and core's answer");
    choose(&mut settings, "save-format-bit-depth", "down", budget).await;

    let sixteen = BridgeSavePreset {
        codec: BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::Bits16 },
        ..flac()
    };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(sixteen)]);
    assert_eq!(settings.node("ComboBox", "Bit depth")["aria"]["value"], "16-bit");
    settings.finish();
}

#[gpui::test]
async fn choosing_bitrate_shows_the_new_rate(_cx: &mut TestAppContext) {
    let mut settings = open_format(two_formats(), "save-format-mp3").await;
    let budget = WorkBudget::discrete("choosing_bitrate_shows_the_new_rate")
        .allow_draws(3, "the key, the chosen rate and core's answer");
    choose(&mut settings, "save-format-bitrate", "up", budget).await;

    let lower = BridgeSavePreset { codec: BridgeSaveCodec::Mp3 { bitrate_kbps: 256 }, ..mp3() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(lower)]);
    assert_eq!(settings.node("ComboBox", "Bitrate")["aria"]["value"], "256 kbps");
    settings.finish();
}

#[gpui::test]
async fn choosing_the_chosen_format_again_writes_nothing(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    let budget = WorkBudget::discrete("choosing_the_chosen_format_again_writes_nothing");
    settings.window.click("save-format-format");
    settings.app.settle().expect("the menu opens");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("change_save_preset_format"), Vec::<String>::new());
    settings.finish();
}

#[gpui::test]
async fn choosing_the_chosen_rate_again_writes_nothing(_cx: &mut TestAppContext) {
    let mut settings = open_format(two_formats(), "save-format-mp3").await;
    let budget = WorkBudget::discrete("choosing_the_chosen_rate_again_writes_nothing");
    settings.window.click("save-format-bitrate");
    settings.app.settle().expect("the menu opens");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("replace_save_preset"), Vec::<String>::new());
    settings.finish();
}

#[gpui::test]
async fn renaming_a_format_shows_the_new_name(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    type_name(&mut settings, "Car FLAC");

    let budget = WorkBudget::discrete("renaming_a_format_shows_the_new_name")
        .allow_draws(3, "the key, core's answer and the new name");
    settings.interaction(budget, |window| window.shortcut("enter"));

    let renamed = BridgeSavePreset { name: "Car FLAC".into(), ..flac() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(renamed)]);
    assert!(settings.texts().contains(&"Car FLAC".to_string()));
    settings.finish();
}

#[gpui::test]
async fn renaming_to_a_taken_name_shows_the_field_error(_cx: &mut TestAppContext) {
    let mut settings = open_format(two_formats(), "save-format-flac").await;
    type_name(&mut settings, "MP3");

    let budget = WorkBudget::discrete("renaming_to_a_taken_name_shows_the_field_error")
        .allow_draws(3, "the key and core's refusal");
    settings.interaction(budget, |window| window.shortcut("enter"));

    let taken = BridgeSavePreset { name: "MP3".into(), ..flac() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(taken)]);
    let field = settings.window.visual.debug_bounds("save-format-name").expect("the name field");
    let painted = settings.window.painted_texts();
    let error = painted.iter().find(|(text, _)| text == "Another format has this name.");
    let (_, error) = error.expect("the sheet paints the error");
    assert!(error.top() >= field.bottom(), "{error:?} is not under {field:?}");
    assert!(field.left() <= error.left() && error.left() < field.right(), "{error:?} {field:?}");
    assert!(!takes_clicks(&settings.node("DefaultButton", "Done")));
    let row = words_in(&mut settings, "save-format-flac");
    assert!(row.contains(&"FLAC".to_string()), "{row:?}");
    settings.finish();
}

#[gpui::test]
async fn leaving_the_name_field_writes_the_name(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    type_name(&mut settings, "Car FLAC");

    let budget = WorkBudget::discrete("leaving_the_name_field_writes_the_name")
        .allow_draws(4, "the key, the moved focus, core's answer and the new name");
    settings.interaction(budget, |window| window.shortcut("tab"));

    let renamed = BridgeSavePreset { name: "Car FLAC".into(), ..flac() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(renamed)]);
    settings.finish();
}

#[gpui::test]
async fn a_failed_rename_keeps_the_typed_name_and_can_be_sent_again(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    let line = &settings.app.host.line;
    line.refuse_next("replace_save_preset", BridgeError::config("The disk is full"));

    let budget = WorkBudget::discrete("a_failed_rename_keeps_the_typed_name_and_can_be_sent_again")
        .allow_draws(4, "the key, core's failure, the alert and the field's leaving");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert!(settings.window.alert_message().is_some());
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
    // The alert takes the focus from the field, which sends nothing.
    assert_eq!(settings.writes("replace_save_preset").len(), 1);

    settings.window.shortcut("enter");
    settings.app.settle().expect("the alert closes");
    settings.window.shortcut("enter");
    settings.app.settle().expect("the second write returns");

    assert_eq!(settings.writes("replace_save_preset").len(), 2);
    assert_eq!(settings.window.alert_message(), None);
    assert!(settings.texts().contains(&"Car FLAC".to_string()));
    settings.finish();
}

#[gpui::test]
async fn a_name_typed_back_while_a_rename_runs_is_written(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    let line = settings.app.host.line.clone();
    line.hold("replace_save_preset");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    type_name(&mut settings, "FLAC");

    let budget = WorkBudget::discrete("a_name_typed_back_while_a_rename_runs_is_written")
        .allow_draws(5, "the key, and each write's new name in the row and its return");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        // The second name waits for core's answer to the first.
        assert_eq!(line.call_count("replace_save_preset"), 1);
        line.release("replace_save_preset");
    });

    let renamed = BridgeSavePreset { name: "Car FLAC".into(), ..flac() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(renamed), replaced(flac())]);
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
    line.hold("replace_save_preset");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    type_name(&mut settings, "MP3");

    let budget = WorkBudget::discrete("a_taken_name_typed_while_a_rename_runs_stays_in_its_field")
        .allow_draws(5, "the key, the first name's new row and return, and the second's refusal");
    settings.interaction(budget, |window| {
        window.shortcut("enter");
        window.visual.run_until_parked();
        line.release("replace_save_preset");
    });

    assert_eq!(settings.writes("replace_save_preset").len(), 2);
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "MP3");
    assert!(settings.texts().contains(&"Another format has this name.".to_string()));
    settings.finish();
}

/// The FLAC sheet with its name "Car FLAC" sent and core's answer held.
async fn send_a_name_and_hold(library: FakeLibrary) -> Settings {
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");
    settings.app.host.line.hold("replace_save_preset");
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
        line.release("replace_save_preset");
    });

    let named = |name: &str| replaced(BridgeSavePreset { name: name.into(), ..flac() });
    assert_eq!(settings.writes("replace_save_preset"), [named("Car FLAC"), named("Car")]);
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
        line.release("replace_save_preset");
    });

    let named = |name: &str| BridgeSavePreset { name: name.into(), ..flac() };
    let both = BridgeSavePreset {
        codec: BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::Bits16 },
        ..named("Car")
    };
    assert_eq!(
        settings.writes("replace_save_preset"),
        [replaced(named("Car FLAC")), replaced(named("Car")), replaced(both)]
    );
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car");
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
    assert_eq!(settings.writes("replace_save_preset"), Vec::<String>::new());
    let budget = WorkBudget::discrete("a_quality_chosen_while_a_format_waits_keeps_the_format")
        .allow_draws(3, "the key, the chosen rate and core's answer");
    settings.interaction(budget, |window| window.shortcut("enter"));

    let codec = BridgeSaveCodec::Aac { bitrate_kbps: 256 };
    let lower = BridgeSavePreset { name: "AAC".into(), codec, ..mp3() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(lower)]);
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
    assert_eq!(settings.writes("replace_save_preset"), Vec::<String>::new());
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "MP3");
    assert_eq!(settings.node("ComboBox", "Bitrate")["aria"]["value"], "320 kbps");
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
        line.release("replace_save_preset");
        line.hand_on("replace_save_preset");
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
async fn choosing_a_codec_stores_the_typed_name_first(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(|stored| answer_wav(stored, "Car FLAC"));
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "Car FLAC");

    let budget = WorkBudget::discrete("choosing_a_codec_stores_the_typed_name_first")
        .allow_draws(12, "the press, its release, the menu, its mark, and each write's answers");
    let calls = settings.calls_of(budget, |window| {
        // The press takes the focus from the field, which sends the name.
        window.click("save-format-format");
        window.visual.run_until_parked();
        window.shortcut("down");
        window.visual.run_until_parked();
        window.shortcut("enter");
    });

    let calls: Vec<_> = calls.iter().map(|call| (call.name.as_str(), &*call.arguments)).collect();
    let renamed = replaced(BridgeSavePreset { name: "Car FLAC".into(), ..flac() });
    let changed = ("change_save_preset_format", "flac, Wav, 0");
    assert_eq!(calls, [("replace_save_preset", renamed.as_str()), changed]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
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
        line.release("replace_save_preset");
    });

    assert_eq!(settings.writes("change_save_preset_format"), ["flac, Wav, 0"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
    settings.finish();
}

#[gpui::test]
async fn a_refused_name_stays_as_the_codec_changes(_cx: &mut TestAppContext) {
    let mut library = two_formats();
    // Core renames the format after its codec, since the stored name is still "FLAC".
    library.script_saving = Some(|stored| answer_wav(stored, "WAV"));
    let mut settings = open_format(library, "save-format-flac").await;
    settings.read_aloud();
    type_name(&mut settings, "MP3");

    let budget = WorkBudget::discrete("a_refused_name_stays_as_the_codec_changes").allow_draws(
        11,
        "the press, its release, the menu, its mark, the refusal and the new codec",
    );
    settings.interaction(budget, |window| {
        window.click("save-format-format");
        window.visual.run_until_parked();
        window.shortcut("down");
        window.visual.run_until_parked();
        window.shortcut("enter");
    });

    let taken = BridgeSavePreset { name: "MP3".into(), ..flac() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(taken)]);
    assert_eq!(settings.writes("change_save_preset_format"), ["flac, Wav, 0"]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "MP3");
    assert!(settings.texts().contains(&"Another format has this name.".to_string()));
    assert!(!takes_clicks(&settings.node("DefaultButton", "Done")));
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
    line.refuse_next("replace_save_preset", BridgeError::config("The disk is full"));

    let budget = WorkBudget::discrete("a_failed_name_stays_as_the_codec_changes")
        .allow_draws(4, "the failure, its alert and the new codec");
    settings.interaction(budget, |_| line.release("replace_save_preset"));

    assert!(settings.window.alert_message().is_some());
    let renamed = BridgeSavePreset { name: "Car FLAC".into(), ..flac() };
    assert_eq!(settings.writes("replace_save_preset"), [replaced(renamed)]);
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
    line.refuse_next("replace_save_preset", BridgeError::config("The disk is full"));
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
    let renamed = replaced(BridgeSavePreset { name: "Car FLAC".into(), ..flac() });
    let changed = ("change_save_preset_format", "flac, Wav, 0");
    assert_eq!(calls, [("replace_save_preset", renamed.as_str()), changed]);
    assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], "WAV");
    assert_eq!(settings.node("TextInput", "Name")["aria"]["value"], "Car FLAC");
    settings.finish();
}

/// Sends a taken name from the FLAC sheet and holds core's refusal.
async fn send_a_taken_name() -> Settings {
    let mut settings = open_format(two_formats(), "save-format-flac").await;
    type_name(&mut settings, "MP3");
    settings.read_aloud();
    settings.app.host.line.hold("replace_save_preset");
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();
    settings
}

/// Hands on the refusal and checks that the window's alert says it.
fn expect_refusal_in_an_alert(mut settings: Settings) {
    settings.app.settle().expect("the refused write returns");
    assert_eq!(settings.writes("replace_save_preset").len(), 1);
    assert_eq!(settings.window.alert_message().as_deref(), Some("Another format has this name."));
    settings.finish();
}

#[gpui::test]
async fn a_name_refused_after_done_shows_on_an_alert(_cx: &mut TestAppContext) {
    let mut settings = send_a_taken_name().await;
    settings.window.click("save-format-done");
    settings.app.cx.run_until_parked();
    assert!(settings.window.visual.debug_bounds("save-format-done").is_none());

    settings.app.host.line.release("replace_save_preset");
    expect_refusal_in_an_alert(settings);
}

#[gpui::test]
async fn a_name_refused_as_the_editor_starts_to_close_shows_on_an_alert(_cx: &mut TestAppContext) {
    let mut settings = send_a_taken_name().await;
    settings.app.host.line.release("replace_save_preset");
    settings.window.click("save-format-done");

    expect_refusal_in_an_alert(settings);
}

#[gpui::test]
async fn a_name_refused_as_the_page_changes_shows_on_an_alert(_cx: &mut TestAppContext) {
    let mut settings = send_a_taken_name().await;
    settings.app.select_settings_page(SettingsPage::Library);
    settings.app.cx.run_until_parked();

    settings.app.host.line.release("replace_save_preset");
    expect_refusal_in_an_alert(settings);
}

#[gpui::test]
async fn done_closes_the_editor(_cx: &mut TestAppContext) {
    let mut settings = open_format(FakeLibrary::new("library-1"), "save-format-flac").await;

    let budget = WorkBudget::discrete("done_closes_the_editor");
    settings.interaction(budget, |window| window.click("save-format-done"));

    assert!(!settings.texts().contains(&"Done".to_string()));
    assert_eq!(settings.writes("replace_save_preset"), Vec::<String>::new());
    settings.finish();
}

#[gpui::test]
async fn requesting_deletion_names_the_format(_cx: &mut TestAppContext) {
    let mut settings = open_pane(two_formats()).await;
    settings.read_aloud();
    settings.window.click("save-format-more-flac");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down down");
    settings.app.settle().expect("the menu marks Delete");

    let budget = WorkBudget::discrete("requesting_deletion_names_the_format");
    settings.interaction(budget, |window| window.shortcut("enter"));

    settings.node("AlertDialog", "Delete the FLAC format?");
    assert_eq!(settings.writes("delete_save_preset"), Vec::<String>::new());
    settings.finish();
}

/// A file name pattern whose preview ends in `extension`.
fn file_name_preview(extension: &str) -> BridgeSaveFilenamePattern {
    BridgeSaveFilenamePattern {
        pieces: Vec::new(),
        note: BridgeSaveNameNote::Preview {
            parts: vec![
                BridgeSaveNamePreviewPart::TrackTitle,
                BridgeSaveNamePreviewPart::Text { text: extension.into() },
            ],
        },
        add_values: None,
    }
}

#[gpui::test]
async fn confirming_deletion_updates_formats_and_the_preview(_cx: &mut TestAppContext) {
    let mut library = two_formats();
    let saving = &mut library.seed.as_mut().expect("the library has a seed").saving;
    saving.last_save_preset = flac();
    saving.filename_pattern = file_name_preview(".flac");
    library.script_saving = Some(|stored: &FakeStoredSettings| {
        let mut previews = stored.previews.lock().unwrap();
        previews.set(mp3().codec, vec![Ok(file_name_preview(".mp3"))]);
    });
    let mut settings = open_pane(library).await;
    settings.window.click("save-format-more-flac");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down down enter");
    settings.app.settle().expect("the alert asks");
    settings.read_aloud();

    let budget = WorkBudget::discrete("confirming_deletion_updates_formats_and_the_preview")
        .allow_draws(4, "the press, the release, core's answer and the formats");
    settings.interaction(budget, |window| window.screen_reader_click("Button", "Delete"));

    assert_eq!(settings.writes("delete_save_preset"), ["flac"]);
    let texts = settings.texts();
    assert!(!texts.contains(&"FLAC".to_string()), "{texts:?}");
    assert!(texts.contains(&"MP3".to_string()), "{texts:?}");
    assert!(texts.iter().any(|text| text.ends_with(".mp3")), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn the_only_format_cannot_be_deleted(_cx: &mut TestAppContext) {
    let mut settings = open_pane(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.window.click("save-format-more-flac");
    settings.app.settle().expect("the menu opens");

    assert!(!takes_clicks(&settings.node("MenuItemRadio", "Delete…")));
    settings.finish();
}

macro_rules! format_editor_test {
    ($name:ident, $row:literal, $format:literal, $control:literal, $value:literal) => {
        #[gpui::test]
        async fn $name(_cx: &mut TestAppContext) {
            let mut settings = open_format(every_format(), $row).await;

            assert_eq!(settings.node("ComboBox", "Format")["aria"]["value"], $format);
            assert_eq!(settings.node("ComboBox", $control)["aria"]["value"], $value);
            settings.finish();
        }
    };
}

format_editor_test!(
    the_wav_editor_has_a_bit_depth,
    "save-format-wav",
    "WAV",
    "Bit depth",
    "Same as source"
);
format_editor_test!(
    the_aiff_editor_has_a_bit_depth,
    "save-format-aiff",
    "AIFF",
    "Bit depth",
    "Same as source"
);
format_editor_test!(the_mp3_editor_has_a_bitrate, "save-format-mp3", "MP3", "Bitrate", "320 kbps");
format_editor_test!(the_aac_editor_has_a_bitrate, "save-format-aac", "AAC", "Bitrate", "256 kbps");
format_editor_test!(
    the_opus_editor_has_a_bitrate,
    "save-format-opus",
    "Opus",
    "Bitrate",
    "192 kbps"
);
