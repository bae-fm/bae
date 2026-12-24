//! *Cut*, *Copy* and *Paste* of the Edit menu act on the search field's text, and are on only
//! where it can do what they say, with the card showing. The Mac's `EditMenuClipboardTests`.

use bae_gpui_app_host::FakeApp;
use gpui::TestAppContext;

use super::{album, draws, open, search, type_and_answer, Found};
use crate::main_window::app_stage::{at, click};

/// Opens the Edit menu.
fn open_edit_menu(app: &mut FakeApp) {
    let title = at(app, "Edit");
    click(&mut app.window, title);
    app.settle().unwrap();
}

/// Whether the open menu offers each of `lines`.
fn offered<const N: usize>(app: &mut FakeApp, lines: [&str; N]) -> [bool; N] {
    app.window.visual.update(|window, _| window.refresh());
    app.settle().unwrap();
    let painted = app.window.painted_semantics();
    lines.map(|line| {
        // A menu's line says its words in a text inside it, and is off or on itself.
        let words = painted.iter().rev().find(|(said, _)| said.label.as_deref() == Some(line));
        let middle = words.unwrap_or_else(|| panic!("the menu has no {line}")).1.center();
        let mut rows = painted.iter().rev();
        let row = rows
            .find(|(row, bounds)| row.native.starts_with("menuitem") && bounds.contains(&middle));
        row.unwrap_or_else(|| panic!("{line} stands in no menu line")).0.enabled
    })
}

/// Whether the Edit menu offers each of `lines` now.
fn edit_menu<const N: usize>(app: &mut FakeApp, lines: [&str; N]) -> [bool; N] {
    open_edit_menu(app);
    let offered = offered(app, lines);
    app.window.shortcut("escape");
    app.settle().unwrap();
    offered
}

fn choose_edit(app: &mut FakeApp, line: &str) {
    open_edit_menu(app);
    let line = at(app, line);
    click(&mut app.window, line);
    app.settle().unwrap();
}

fn clipboard(app: &mut FakeApp) -> Option<String> {
    app.cx.update(|cx| cx.read_from_clipboard()).and_then(|item| item.text())
}

#[gpui::test]
async fn clipboard_items_follow_what_the_focused_text_can_do(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, "Album", Found { albums: vec![album(40)], ..Found::default() }.results());
    // Text in the field, none of it selected, and nothing on the clipboard.
    assert_eq!(edit_menu(&mut app, ["Cut", "Copy", "Paste"]), [false, false, false]);
    app.window.shortcut("ctrl-a");
    assert_eq!(edit_menu(&mut app, ["Cut", "Copy", "Paste"]), [true, true, false]);
    choose_edit(&mut app, "Copy");
    assert_eq!(clipboard(&mut app).as_deref(), Some("Album"));
    assert_eq!(edit_menu(&mut app, ["Paste"]), [true]);
    assert!(draws(&mut app, "search-album-album-40"), "the menu bar leaves the card");
    app.finish();
}

/// The Edit menu read between keystrokes, after each keystroke's results arrive, offers
/// *Select all* for the field's text and *Copy* once some is selected.
#[gpui::test]
async fn search_fields_text_copies_while_results_arrive(_cx: &mut TestAppContext) {
    let query = "Album 4";
    let results = || Found { albums: vec![album(40)], ..Found::default() }.results();
    let mut app = open(|_| {}).await;
    super::focus_field(&mut app);
    let (mut searched, mut revision) = (String::new(), 0);
    let mut typed = String::new();
    for letter in query.chars() {
        typed.push(letter);
        // The search trims the text, so a space at the end searches for nothing new.
        let text = typed.trim().to_owned();
        if text == searched {
            app.window.type_text(&letter.to_string());
        } else {
            revision += 1;
            type_and_answer(&mut app, &letter.to_string(), &text, revision, results());
            searched = text;
        }
        app.settle().unwrap();
        assert_eq!(edit_menu(&mut app, ["Copy", "Select all"]), [false, true], "after {letter}");
    }
    choose_edit(&mut app, "Select all");
    choose_edit(&mut app, "Copy");
    assert_eq!(clipboard(&mut app).as_deref(), Some(query));
    app.finish();
}
