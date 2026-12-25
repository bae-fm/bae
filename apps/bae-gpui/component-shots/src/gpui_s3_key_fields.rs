use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone, text_direction::TextDirection, theme::GpuiWindowTheme,
};
use bae_gpui_bae_kit_views::{GpuiNotice, NoticeHeading, NoticeLook, NoticeRow};
use bae_gpui_components::GpuiS3KeyFields;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, AppContext, Focusable, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Empty,
    Typed,
    IdFocused,
    Refused,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.s3-key-fields.empty", |w, cx| draw(State::Empty, w, cx)),
    component("gpui.component.s3-key-fields.typed", |w, cx| draw(State::Typed, w, cx)),
    component("gpui.component.s3-key-fields.id-focused", |w, cx| draw(State::IdFocused, w, cx)),
    component("gpui.component.s3-key-fields.refused", |w, cx| draw(State::Refused, w, cx)),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let fields = window.use_keyed_state("s3-key-fields", cx, |window, cx| {
        let (access_key, secret_key) = match state {
            State::Empty => ("", ""),
            _ => ("AKIA4EXAMPLENEW", "abcdefghijkl"),
        };
        let fields = GpuiS3KeyFields::new(
            access_key.into(),
            secret_key.into(),
            &cx.new(|_| look.strings()),
            GpuiWindowTheme::fixed(theme, cx),
            window,
            cx,
        );
        for editor in [&fields.access_key, &fields.secret_key] {
            editor.update(cx, |editor, _| editor.freeze_caret());
        }
        if state == State::IdFocused {
            fields.access_key.focus_handle(cx).focus(window, cx);
        }
        Rc::new(fields)
    });
    let fields = fields.read(cx).clone();
    let refusal = (state == State::Refused).then(|| {
        GpuiNotice::new(
            "s3-key-refusal",
            NoticeHeading::Titled {
                title: "Could not use this key".into(),
                advice: Some("Check the access key ID and secret access key.".into()),
                listed: Vec::new(),
            },
            StatusTone::Danger,
            NoticeLook::Quiet(NoticeRow::default()),
        )
        .element(theme, &strings, cx)
    });
    preview(div().w_full().child(fields.element(
        refusal,
        &strings,
        TextDirection::LeftToRight,
        theme,
        window,
        cx,
    )))
}
