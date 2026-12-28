//! A field of the person editor, and the menu of its sources drawn open under it.

use std::rc::Rc;

use bae_gpui_bae_kit::{text_direction::TextDirection, BridgePersonSource};
use bae_gpui_bae_kit_services::{SourceMenuAnswer, SourceMenuLine, SourceMenuModel, SourceMenuRow};
use bae_gpui_bae_kit_views::{control::Control, MenuKind, PopUpButtonFace, PopUpFace};
use bae_gpui_library_browse::{source_menu_lines, GpuiSourceField, PersonField};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, ParentElement, Pixels, Styled, Window};

use crate::{
    gpui_menu,
    scenes::{component, preview, ComponentDraw},
};

const BIO: &str = "Juno Vale is a singer and pianist who writes slow, close songs for voice and \
    piano.";

/// What the open menu under the bio's field has heard from the sources.
#[derive(Clone, Copy)]
enum Menu {
    Closed,
    Asking,
    Busy,
    Answered,
    Offline,
    NoLinkedRecord,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.source-field.name", |window, cx| {
        let pop_up = pop_up("Discogs", false, window, cx);
        preview(field("Name", "Juno Vale", pop_up))
    }),
    component("gpui.component.source-field.bio", |w, cx| bio(Menu::Closed, px(0.), w, cx)),
    component("gpui.component.source-field.asking-each-source", |w, cx| {
        bio(Menu::Asking, px(220.), w, cx)
    }),
    component("gpui.component.source-field.asking-while-musicbrainz-is-busy", |w, cx| {
        bio(Menu::Busy, px(260.), w, cx)
    }),
    component("gpui.component.source-field.each-source-answered", |w, cx| {
        bio(Menu::Answered, px(280.), w, cx)
    }),
    component("gpui.component.source-field.offline", |w, cx| bio(Menu::Offline, px(150.), w, cx)),
    component("gpui.component.source-field.no-linked-record", |w, cx| {
        bio(Menu::NoLinkedRecord, px(110.), w, cx)
    }),
];

fn pop_up(value: &'static str, open: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let focus = window.use_keyed_state("source-pop-up", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    PopUpButtonFace {
        control: Control::new("source", "Source", &focus),
        face: PopUpFace {
            value: value.into(),
            native: false,
            width: None,
            direction: TextDirection::LeftToRight,
            theme: BaeShotLook::theme(),
        },
        expanded: open,
    }
    .element(|_, _| {}, cx)
}

fn field(label: &'static str, value: &'static str, pop_up: AnyElement) -> gpui::Div {
    let field = GpuiSourceField {
        id: "field".into(),
        label: label.into(),
        value: value.into(),
        pop_up,
        theme: BaeShotLook::theme(),
    };
    div().w(px(620.)).child(field)
}

/// The bio's field in a row `height` tall, with its menu as `menu` has it.
fn bio(menu: Menu, height: Pixels, window: &mut Window, cx: &mut App) -> AnyElement {
    let open = !matches!(menu, Menu::Closed);
    // A person who links no record has no source to name.
    let source = match menu {
        Menu::NoLinkedRecord => "Source",
        _ => "Wikipedia",
    };
    let pop_up = pop_up(source, open, window, cx);
    let frame = field("Bio", BIO, pop_up);
    let Some(answer) = answer(menu) else { return preview(frame) };
    let strings = BaeShotLook::strings();
    let entries = source_menu_lines(
        PersonField::Bio,
        Some(answer),
        matches!(menu, Menu::Answered).then_some(BridgePersonSource::Wikipedia),
        String::clone,
        Rc::new(|_, _: &String, _, _| {}),
        Rc::new(|_, _, _| {}),
        &strings,
    );
    let face = gpui_menu::face(entries, None, MenuKind::PopUp, cx);
    // Under the pop-up button, where the app opens it: past the label's line, the button and the
    // gaps between them.
    let menu = div().absolute().top(px(46.)).w_full().flex().justify_end().child(face);
    preview(frame.h(height).relative().child(menu))
}

fn answer(menu: Menu) -> Option<SourceMenuAnswer<String>> {
    let sources = [
        BridgePersonSource::Wikipedia,
        BridgePersonSource::Discogs,
        BridgePersonSource::MusicBrainz,
    ];
    let rows = |lines: [SourceMenuLine<String>; 3]| {
        sources
            .into_iter()
            .zip(lines)
            .map(|(source, line)| SourceMenuRow { source, line })
            .collect()
    };
    let model = match menu {
        Menu::Closed => return None,
        Menu::NoLinkedRecord => return Some(SourceMenuAnswer::NoLinkedRecord),
        Menu::Asking | Menu::Busy => SourceMenuModel {
            rows: rows([SourceMenuLine::Asking, SourceMenuLine::Asking, SourceMenuLine::Asking]),
            musicbrainz_busy: matches!(menu, Menu::Busy),
            unreachable: None,
            discogs_page: None,
        },
        Menu::Answered => SourceMenuModel {
            rows: rows([
                SourceMenuLine::Gives(
                    "Juno Vale is a singer and pianist from Bergen who writes slow, close songs \
                     for voice and piano."
                        .into(),
                ),
                SourceMenuLine::Gives("Singer and pianist from Bergen.".into()),
                SourceMenuLine::Nothing,
            ]),
            musicbrainz_busy: false,
            unreachable: None,
            discogs_page: Some(
                "https://www.discogs.com/artist/1".parse().expect("a valid address"),
            ),
        },
        Menu::Offline => SourceMenuModel {
            rows: Vec::new(),
            musicbrainz_busy: false,
            unreachable: Some(sources.into()),
            discogs_page: None,
        },
    };
    Some(SourceMenuAnswer::Sources(model))
}
