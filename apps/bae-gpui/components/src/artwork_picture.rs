use std::sync::Arc;

use bae_gpui_bae_kit::{theme::GpuiThemeIcon, ImageTurn};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageRequest, ImageStore, LibraryImages};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control},
    shot_elements::{shot_button, Role as ShotRole, Semantics},
};
use gpui::{
    div, px, AnyElement, Context, FocusHandle, IntoElement, ParentElement, Render, RenderImage,
    Role, SharedString, StatefulInteractiveElement, Styled, Task, Window,
};

use crate::Artwork;

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum PictureSlot {
    Cover {
        missing: SharedString,
        loading: SharedString,
        retry: SharedString,
        retry_help: SharedString,
    },
    Avatar {
        initials: SharedString,
    },
}

#[derive(PartialEq)]
struct PictureRequest {
    source: ImageContent,
    pixels: u32,
    scale: f32,
}

enum PictureState<H> {
    Loading { demand: ImageRequest<H>, _task: Task<()> },
    Missing,
    Ready(Arc<RenderImage>),
    Failed,
}

struct Binding<H> {
    images: LibraryImages<H>,
    picture: PictureRequest,
    turn: ImageTurn,
    state: PictureState<H>,
}

impl<H: ImageCore> Binding<H> {
    fn ask(
        images: LibraryImages<H>,
        picture: PictureRequest,
        turn: ImageTurn,
        cx: &Context<ArtworkPicture<H>>,
    ) -> Self {
        let state = if let Some(image) = images.cached_image(&picture.source, picture.pixels) {
            PictureState::Ready(image)
        } else {
            let demand = images.request_image(picture.source.clone(), picture.pixels, turn);
            let task = demand.present(cx, |leaf, answer, cx| {
                let binding = leaf.binding.as_mut().expect("the mounted picture has a binding");
                binding.state = match answer {
                    Ok(Some(image)) => PictureState::Ready(image),
                    Ok(None) => PictureState::Missing,
                    Err(_) => PictureState::Failed,
                };
                cx.notify();
            });
            PictureState::Loading { demand, _task: task }
        };
        Self { images, picture, turn, state }
    }
}

pub(crate) struct ArtworkPicture<H> {
    style: Artwork,
    slot: PictureSlot,
    binding: Option<Binding<H>>,
    retry_focus: FocusHandle,
}

impl<H: ImageCore> ArtworkPicture<H> {
    pub(crate) fn new(style: Artwork, slot: PictureSlot, cx: &mut Context<Self>) -> Self {
        Self { style, slot, binding: None, retry_focus: cx.focus_handle() }
    }

    pub(crate) fn bind(
        &mut self,
        style: Artwork,
        slot: PictureSlot,
        images: &LibraryImages<H>,
        source: ImageContent,
        scale: f32,
        turn: ImageTurn,
        cx: &mut Context<Self>,
    ) {
        self.style = style;
        self.slot = slot;
        let picture = PictureRequest {
            source,
            pixels: ImageStore::<H>::pixel_width(style.side.into(), scale),
            scale,
        };
        if let Some(binding) = self
            .binding
            .as_mut()
            .filter(|binding| binding.picture == picture && binding.images.same_library(images))
        {
            if turn != binding.turn {
                binding.turn = turn;
                if let PictureState::Loading { demand, .. } = &binding.state {
                    demand.set_turn(turn);
                }
            }
        } else {
            drop(self.binding.take());
            self.binding = Some(Binding::ask(images.clone(), picture, turn, cx));
        }
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        if let Some(binding) =
            self.binding.take_if(|binding| matches!(binding.state, PictureState::Failed))
        {
            self.binding = Some(Binding::ask(binding.images, binding.picture, binding.turn, cx));
            cx.notify();
        }
    }

    fn retry_tile(
        &self,
        label: SharedString,
        help: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let style = self.style;
        let icon = if style.side < px(56.) { GpuiThemeIcon::MEDIUM } else { GpuiThemeIcon::LARGE };
        let control = Control::new("artwork-retry", label.clone(), &self.retry_focus);
        let button = control
            .element(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(style.mask.radius(style.side))
                    .bg(style.theme.accent().opacity(0.14))
                    .child(symbol("refresh.svg", icon.symbol_size(), style.theme.accent())),
                Role::Button,
                style.theme,
            )
            .tooltip(help_tip(help, style.theme));
        let leaf = cx.weak_entity();
        let button = control.action(button, false, move |_, cx| {
            drop(leaf.update(cx, |leaf, cx| leaf.retry(cx)));
        });
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(label.to_string());
        style.frame(shot_button(button, semantics, &control.focus, cx))
    }
}

impl<H: ImageCore> Render for ArtworkPicture<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let _ = window;
        let state = &self.binding.as_ref().expect("a picture binds before it renders").state;
        if let PictureState::Ready(image) = state {
            return self.style.face(Some(image.clone()), None, cx);
        }
        match &self.slot {
            PictureSlot::Cover { retry, retry_help, .. }
                if matches!(state, PictureState::Failed) =>
            {
                self.retry_tile(retry.clone(), retry_help.clone(), cx)
            }
            PictureSlot::Cover { loading, .. } if matches!(state, PictureState::Loading { .. }) => {
                self.style.loading(loading.clone(), cx)
            }
            PictureSlot::Cover { missing, .. } => self.style.face(None, Some(missing.clone()), cx),
            PictureSlot::Avatar { initials } => {
                crate::Avatar::initials(initials.clone(), self.style, cx)
            }
        }
    }
}
