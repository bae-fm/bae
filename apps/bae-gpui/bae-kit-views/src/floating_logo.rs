use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use gpui::{
    canvas, div, AnyElement, App, Bounds, ContentMask, Context, Entity, IntoElement, ParentElement,
    Pixels, Render, Styled, Subscription, Window,
};

use crate::{shot_elements::labelled_image, view_work_counter::ViewWorkCounter, Logo};

/// Where a screen leaves room for its logo, which a [`FloatingLogo`] draws there.
#[derive(Default)]
pub struct LogoSlot(Cell<Option<(Bounds<Pixels>, ContentMask<Pixels>)>>);

impl LogoSlot {
    /// Forget the place, before the screen lays out anew.
    pub fn clear(&self) {
        self.0.set(None);
    }

    /// The room the logo of width `side` takes in the screen's layout.
    pub fn element(self: &Rc<Self>, side: Pixels, cx: &App) -> AnyElement {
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
/// leaves the screen around it as it is. A window draws it over that screen, not inside it.
pub struct FloatingLogo {
    slot: Rc<LogoSlot>,
    glow: bool,
    theme: Entity<GpuiWindowTheme>,
    _theme: Subscription,
}

impl FloatingLogo {
    pub fn new(
        slot: Rc<LogoSlot>,
        glow: bool,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observed = cx.observe(&theme, |_, _, cx| cx.notify());
        Self { slot, glow, theme, _theme: observed }
    }
}

impl Render for FloatingLogo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let glow = self.glow;
        let slot = self.slot.clone();
        div().absolute().top_0().left_0().size_full().child(
            canvas(
                |_, _, _| (),
                move |_, (), window, cx| {
                    let Some((bounds, mask)) = slot.0.get() else { return };
                    let logo = Logo { side: bounds.size.width, bob: true, glow, theme };
                    window.with_content_mask(Some(mask), |window| {
                        logo.paint("floating-logo".into(), bounds, window, cx)
                    });
                },
            )
            .size_full(),
        )
    }
}
