use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{theme::GpuiThemeIcon, BridgePictureTurn};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageResult, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    rounded,
    shot_elements::{shot_button, Role as ShotRole, Semantics},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Context, FocusHandle, IntoElement,
    ParentElement, Render, Role, SharedString, Styled, Window,
};

use crate::{artwork::LoadWords, Artwork, PictureLoad};

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum PictureSlot {
    Cover { missing: SharedString, words: LoadWords },
    Avatar { initials: SharedString },
}

pub(crate) struct ArtworkPicture<H> {
    style: Artwork,
    slot: PictureSlot,
    load: Option<PictureLoad<H>>,
    retry_focus: FocusHandle,
}

impl<H: ImageCore> ArtworkPicture<H> {
    pub(crate) fn new(style: Artwork, slot: PictureSlot, cx: &mut Context<Self>) -> Self {
        Self { style, slot, load: None, retry_focus: cx.focus_handle() }
    }

    pub(crate) fn bind(
        &mut self,
        style: Artwork,
        slot: PictureSlot,
        images: &ImageStore<H>,
        source: ImageContent,
        scale: f32,
        turn: BridgePictureTurn,
        cx: &mut Context<Self>,
    ) {
        self.style = style;
        self.slot = slot;
        let (side, fit) = (style.decode_side(), style.picture_fit());
        if let Some(load) =
            self.load.as_mut().filter(|load| load.asks_for(images, &source, side, fit, scale))
        {
            load.set_turn(turn);
        } else {
            let earlier = self.load.take();
            let load = PictureLoad::ask_after(
                earlier,
                images,
                source,
                side,
                fit,
                scale,
                turn,
                cx,
                Self::answered,
            );
            self.load = Some(load);
        }
    }

    fn answered(&mut self, answer: ImageResult, cx: &mut Context<Self>) {
        self.load.as_mut().expect("the mounted picture has a load").answer(answer);
        cx.notify();
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        if let Some(load) = self.load.take_if(|load| load.failed()) {
            self.load = Some(load.retried(cx, Self::answered));
            cx.notify();
        }
    }

    fn retry_tile(
        &self,
        label: SharedString,
        help: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let control = Control::new("artwork-retry", label, &self.retry_focus);
        let leaf = cx.weak_entity();
        self.style.retry_tile(control, help, cx, move |_, cx| {
            leaf.update_unless_released(cx, |leaf, cx| leaf.retry(cx));
        })
    }
}

impl Artwork {
    /// The tile in the artwork's geometry that asks for a failed picture
    /// again.
    pub fn retry_tile(
        self,
        control: Control,
        help: SharedString,
        cx: &App,
        retry: impl Fn(&mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let icon = if self.side < px(56.) { GpuiThemeIcon::MEDIUM } else { GpuiThemeIcon::LARGE };
        let button = control
            .element(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .map(|button| rounded(button, self.mask.corners(self.side)))
                    .bg(self.theme.accent().opacity(0.14))
                    .child(symbol("refresh.svg", icon.symbol_size(), self.theme.accent())),
                Role::Button,
                self.theme,
            )
            .help_tag(help, self.theme);
        // Enter on the focused tile retries. It does not reach a control that
        // contains the tile.
        let button = control.action(button, OnReturn::PressItself, retry);
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(control.label.to_string());
        self.frame(shot_button(button, semantics, &control.focus, cx))
    }
}

impl<H: ImageCore> Render for ArtworkPicture<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let load = self.load.as_ref().expect("a picture binds before it renders");
        if let Some(image) = load.image() {
            return self.style.face(Some(image.clone()), None, cx);
        }
        match &self.slot {
            PictureSlot::Cover { words, .. } if load.failed() => {
                self.retry_tile(words.retry.clone(), words.retry_help.clone(), cx)
            }
            PictureSlot::Cover { words, .. } if load.loading() => {
                self.style.loading(Some(words.loading.clone()), window, cx)
            }
            PictureSlot::Cover { missing, .. } => self.style.face(None, Some(missing.clone()), cx),
            PictureSlot::Avatar { initials } => {
                crate::Avatar::initials(initials.clone(), self.style)
            }
        }
    }
}
