use std::sync::Arc;

use bae_gpui_bae_kit::{BridgePictureFit, BridgePictureTurn};
use bae_gpui_bae_kit_services::{
    ImageContent, ImageCore, ImageFailure, ImageRequest, ImageResult, ImageStore, LightboxFailure,
};
use gpui::{Context, Pixels, RenderImage, Task};

enum State {
    Loading {
        demand: ImageRequest,
        _task: Task<()>,
        /// The same picture at the size it was asked for before.
        previous: Option<Arc<RenderImage>>,
    },
    Missing,
    Ready(Arc<RenderImage>),
    Failed(ImageFailure),
}

/// One picture asked of a library at one size, and what the library has
/// answered. Dropping it ends the request.
pub struct PictureLoad<H> {
    images: ImageStore<H>,
    source: ImageContent,
    pixels: u32,
    fit: BridgePictureFit,
    scale: f32,
    turn: BridgePictureTurn,
    state: State,
}

impl<H: ImageCore> PictureLoad<H> {
    /// Ask for `source` for a slot `side` points wide at `scale` that shows it as
    /// `fit` says. A picture the library holds decoded is ready at once.
    /// Otherwise `receive` gets the answer, which its owner hands to
    /// [`PictureLoad::answer`].
    pub fn ask<T: 'static>(
        images: &ImageStore<H>,
        source: ImageContent,
        side: Pixels,
        fit: BridgePictureFit,
        scale: f32,
        turn: BridgePictureTurn,
        cx: &Context<T>,
        receive: impl FnOnce(&mut T, ImageResult, &mut Context<T>) + 'static,
    ) -> Self {
        let pixels = ImageStore::<H>::pixel_width(side.into(), scale);
        let state = if let Some(image) = images.cached_image(&source, pixels, fit) {
            State::Ready(image)
        } else {
            Self::request(images, &source, pixels, fit, turn, cx, receive)
        };
        Self { images: images.clone(), source, pixels, fit, scale, turn, state }
    }

    /// Ask as [`PictureLoad::ask`] does, in the place of `earlier`, the slot's load until now.
    /// Where `earlier` asked for the same picture, at another size or scale, the new load gives
    /// the picture that `earlier` gave until the library answers.
    pub fn ask_after<T: 'static>(
        earlier: Option<Self>,
        images: &ImageStore<H>,
        source: ImageContent,
        side: Pixels,
        fit: BridgePictureFit,
        scale: f32,
        turn: BridgePictureTurn,
        cx: &Context<T>,
        receive: impl FnOnce(&mut T, ImageResult, &mut Context<T>) + 'static,
    ) -> Self {
        let shown = earlier
            .filter(|load| load.asks_for_picture(images, &source, fit))
            .and_then(|load| load.image().cloned());
        let mut load = Self::ask(images, source, side, fit, scale, turn, cx, receive);
        if let State::Loading { previous, .. } = &mut load.state {
            *previous = shown;
        }
        load
    }

    /// Whether this load asked for `source` of the same library at the size
    /// `side` points take at `scale`, for a slot that shows it as `fit` says.
    pub fn asks_for(
        &self,
        images: &ImageStore<H>,
        source: &ImageContent,
        side: Pixels,
        fit: BridgePictureFit,
        scale: f32,
    ) -> bool {
        self.asks_for_picture(images, source, fit)
            && self.scale == scale
            && self.pixels == ImageStore::<H>::pixel_width(side.into(), scale)
    }

    /// Whether this load asked for `source` of the same library, at any size, for a slot that
    /// shows it as `fit` says.
    fn asks_for_picture(
        &self,
        images: &ImageStore<H>,
        source: &ImageContent,
        fit: BridgePictureFit,
    ) -> bool {
        self.images.same_store(images) && self.source == *source && self.fit == fit
    }

    pub fn set_turn(&mut self, turn: BridgePictureTurn) {
        if turn != self.turn {
            self.turn = turn;
            if let State::Loading { demand, .. } = &self.state {
                demand.set_turn(turn);
            }
        }
    }

    pub fn answer(&mut self, answer: ImageResult) {
        self.state = match answer {
            Ok(Some(image)) => State::Ready(image),
            Ok(None) => State::Missing,
            Err(error) => State::Failed(error),
        };
    }

    /// The load of the same picture again, after it failed.
    pub fn retried<T: 'static>(
        self,
        cx: &Context<T>,
        receive: impl FnOnce(&mut T, ImageResult, &mut Context<T>) + 'static,
    ) -> Self {
        let Self { images, source, pixels, fit, scale, turn, .. } = self;
        let state = Self::request(&images, &source, pixels, fit, turn, cx, receive);
        Self { images, source, pixels, fit, scale, turn, state }
    }

    /// Ask the library for the picture, whose answer `receive` gets.
    fn request<T: 'static>(
        images: &ImageStore<H>,
        source: &ImageContent,
        pixels: u32,
        fit: BridgePictureFit,
        turn: BridgePictureTurn,
        cx: &Context<T>,
        receive: impl FnOnce(&mut T, ImageResult, &mut Context<T>) + 'static,
    ) -> State {
        let demand = images.request(source.clone(), pixels, fit, turn);
        let task = demand.present(cx, receive);
        State::Loading { demand, _task: task, previous: None }
    }

    /// The picture to show now: the one asked for, or while it loads, the one that
    /// [`PictureLoad::ask_after`] kept.
    pub fn image(&self) -> Option<&Arc<RenderImage>> {
        match &self.state {
            State::Ready(image) => Some(image),
            State::Loading { previous, .. } => previous.as_ref(),
            State::Missing | State::Failed(_) => None,
        }
    }

    pub fn loading(&self) -> bool {
        matches!(self.state, State::Loading { .. })
    }

    pub fn failed(&self) -> bool {
        matches!(self.state, State::Failed(_))
    }

    /// Why the load gives a lightbox no picture to show. There is no reason while the library
    /// has yet to answer, for a picture, or for a read that was cancelled or that ended as the
    /// library closes.
    pub(crate) fn lightbox_failure(&self) -> Option<LightboxFailure> {
        match &self.state {
            State::Missing => Some(LightboxFailure::NoBytes),
            State::Failed(error) => LightboxFailure::from_image(error.clone()),
            State::Loading { .. } | State::Ready(_) => None,
        }
    }
}
