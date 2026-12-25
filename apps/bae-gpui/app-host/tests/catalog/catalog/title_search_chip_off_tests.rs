//! The fields of a chip in a pane that is off take no typing, as before the run reaches the
//! search, and their words look the same.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::{AccentChoice, GpuiWindowTheme};
use bae_gpui_release_editing::{
    ChipTrailing, IdentifierBandActions, IdentifierChipStyle, TitleSearch, TitleSearchChip,
};
use gpui::AppContext;

use crate::{
    component_window::dark_theme,
    painted_scene::{Painted, Painter},
    test_strings::english,
};

fn picture(painter: &mut Painter, waiting: bool, enabled: bool) -> Painted {
    painter.paint(move |window, cx| {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::STANDARD), cx);
        let strings = english().into_entity(cx);
        let search = TitleSearch {
            album: "Low Tide Hours".into(),
            artist: "Mara Quill".into(),
            style: IdentifierChipStyle::On,
            waiting,
            trailing: ChipTrailing::Nothing,
        };
        cx.new(|cx| {
            let actions = IdentifierBandActions {
                edit: Rc::new(|_, _, _| {}),
                retry_failed: Rc::new(|_, _| {}),
            };
            let mut chip = TitleSearchChip::new(search, actions, theme, strings, window, cx);
            chip.set_enabled(enabled, window, cx);
            chip
        })
    })
}

#[test]
fn a_pane_that_is_off_draws_the_words_as_waiting_ones() {
    let mut painter = Painter::new();
    let on = picture(&mut painter, false, true);
    let waiting = picture(&mut painter, true, true);
    let off = picture(&mut painter, false, false);

    assert_eq!(off, waiting);
    assert_ne!(off, on);
}
