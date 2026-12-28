//! The cover beside a release's identity, and the header's sizes.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeRadius, ThemeSpace},
    BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus::kept_focus,
    WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, px, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    Role, Styled, Window,
};

use crate::{PictureDrag, PictureOrigin};

/// The release header's sizes, shared with the surfaces that show it.
pub struct ReleaseMetadataLayout;

impl ReleaseMetadataLayout {
    /// The cover beside the album identity.
    pub const COVER_SIZE: Pixels = px(132.);
    /// Between the header's blocks.
    pub const BLOCK_SPACING: Pixels = ThemeSpace::GROUP;
}

/// What a click on a card's cover, and a picture dropped on it, do.
#[derive(Clone)]
pub struct CoverWellCommands {
    /// Opens the change of the cover.
    pub open: WindowAction,
    /// `None` where the well takes no drop.
    pub drop_picture: Option<DropPicture>,
}

/// A card's cover commands, and whether they take input.
pub struct CoverWellActions {
    pub commands: CoverWellCommands,
    /// Off while the release takes no change.
    pub enabled: bool,
}

/// Makes the picture with this file id the cover.
type MakeCover = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// The pictures a well takes, and what makes one of them the cover. A picture from anywhere
/// else is refused.
#[derive(Clone)]
pub struct DropPicture {
    pub from: PictureOrigin,
    /// Makes the dropped picture, named by its file id, the cover.
    pub set: MakeCover,
}

/// A card's cover, or a plain tile where the release has none.
pub struct ReleaseCoverWell {
    pub id: ElementId,
    pub cover: Option<ImageContent>,
    /// `None` where the well takes neither a click nor a drop.
    pub actions: Option<CoverWellActions>,
    pub theme: GpuiTheme,
}

impl ReleaseCoverWell {
    pub fn element<H: ImageCore>(
        self,
        images: &ImageStore<H>,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(ReleaseMetadataLayout::COVER_SIZE, self.theme)
        };
        // The cover is shown large over the release's other pictures.
        let face = match self.cover {
            None => artwork.face(None, None, cx),
            Some(cover) => artwork.load(
                self.id.clone(),
                Some(cover),
                BridgePictureTurn::Focused,
                images,
                strings,
                window,
                cx,
            ),
        };
        // A well that takes no action says nothing about a cover that is not there.
        let Some(CoverWellActions { commands, enabled }) = self.actions else {
            return face;
        };
        let CoverWellCommands { open, drop_picture } = commands;
        let name = text!(strings, Localizable, "Change cover").into_owned();
        let focus = kept_focus(self.id.clone(), window, cx);
        let control = Control::new(self.id, name, &focus).enabled(enabled);
        let view = control.element(div().child(face), Role::Button, self.theme);
        let button =
            control.pressed_button(view, OnReturn::PassOn, move |window, cx| open(window, cx), cx);
        let Some(drop_picture) = drop_picture.filter(|_| enabled) else {
            return button.into_any_element();
        };
        let ring = self.theme.accent();
        let DropPicture { from, set } = drop_picture;
        div()
            .rounded(ThemeRadius::ARTWORK)
            .can_drop(move |drag, _, _| {
                drag.downcast_ref::<PictureDrag>().is_some_and(|drag| drag.origin == from)
            })
            .drag_over::<PictureDrag>(move |style, _, _, _| style.border_2().border_color(ring))
            .on_drop(move |drag: &PictureDrag, window, cx| set(drag.file_id.clone(), window, cx))
            .child(button)
            .into_any_element()
    }
}
