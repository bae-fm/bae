use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_bae_kit_views::{
    shot_elements::labelled_image, view_work_counter::ViewWorkCounter, Logo,
};
use gpui::{
    canvas, div, AnyElement, App, Bounds, ContentMask, Context, Entity, IntoElement, ParentElement,
    Pixels, Render, Styled, Subscription, Window,
};

/// Where the welcome screen leaves room for its logo, which the logo's view draws there.
#[derive(Default)]
pub(crate) struct LogoSlot(Cell<Option<(Bounds<Pixels>, ContentMask<Pixels>)>>);

impl LogoSlot {
    /// Forget the place, before the screen lays out anew.
    pub(crate) fn clear(&self) {
        self.0.set(None);
    }

    /// The room the logo of width `side` takes in the screen's layout.
    pub(crate) fn element(self: &Rc<Self>, side: Pixels, cx: &App) -> AnyElement {
        let size = Logo::size(side);
        let slot = self.clone();
        let room = canvas(
            move |bounds, window, _| slot.0.set(Some((bounds, window.content_mask()))),
            |_, (), _, _| (),
        )
        .w(size.width)
        .h(size.height)
        .flex_none();
        labelled_image("logo", "bae".into(), room, cx)
    }
}

/// The floating logo. It is a view of its own, so that each frame of its motion draws it and
/// leaves the screen around it as it is.
pub(crate) struct GpuiWelcomeLogo {
    slot: Rc<LogoSlot>,
    theme: Entity<GpuiWindowTheme>,
    _theme: Subscription,
}

impl GpuiWelcomeLogo {
    pub(crate) fn new(
        slot: Rc<LogoSlot>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observed = cx.observe(&theme, |_, _, cx| cx.notify());
        Self { slot, theme, _theme: observed }
    }
}

impl Render for GpuiWelcomeLogo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let slot = self.slot.clone();
        div().absolute().top_0().left_0().size_full().child(
            canvas(
                |_, _, _| (),
                move |_, (), window, cx| {
                    let Some((bounds, mask)) = slot.0.get() else { return };
                    let logo = Logo { side: bounds.size.width, bob: true, glow: true, theme };
                    window.with_content_mask(Some(mask), |window| {
                        logo.paint("welcome-logo".into(), bounds, window, cx)
                    });
                },
            )
            .size_full(),
        )
    }
}
