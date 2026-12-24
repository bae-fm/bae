//! A person's kept pictures in the person editor, over the pictures sheet's sample library.

use std::rc::Rc;

use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{FakeImages, FakePeople};
use bae_gpui_library_browse::GpuiKeptPictures;
use bae_gpui_picture_gallery::KeptPictures;
use bae_gpui_shots_harness::Scene;
use gpui::{div, AnyElement, App, AppContext, Entity, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_picture_sections::{self, Sample, PERSON, SAMPLE},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.kept-pictures.one-picture", |w, cx| {
        draw(Sample { kept: 1, ..SAMPLE }, w, cx)
    }),
    component("gpui.component.kept-pictures.two-pictures", |w, cx| draw(SAMPLE, w, cx)),
    component("gpui.component.kept-pictures.second-is-main", |w, cx| {
        draw(Sample { main: 2, ..SAMPLE }, w, cx)
    }),
];

struct Shown {
    pictures: Entity<GpuiKeptPictures<FakePeople, FakeImages>>,
}

fn draw(sample: Sample, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = window.use_keyed_state("kept-pictures", cx, |window, cx| {
        let services = gpui_picture_sections::services(sample, window, cx);
        let kept = cx.new(|cx| KeptPictures::new(&services, PERSON, window, cx));
        let focus = cx.focus_handle();
        let (theme, strings) = (services.theme().clone(), services.strings().clone());
        let stack = cx.new(|cx| Presentations::new(focus, theme, strings, true, window, cx));
        let pictures = cx.new(|cx| {
            GpuiKeptPictures::new(
                services,
                PERSON.into(),
                kept,
                stack,
                Rc::new(|_, _, _| unreachable!("a shot opens no picture dialog")),
                Rc::new(|_, _| ()),
                cx,
            )
        });
        Shown { pictures }
    });
    preview(div().flex().child(shown.read(cx).pictures.clone().into_any_element()))
}
