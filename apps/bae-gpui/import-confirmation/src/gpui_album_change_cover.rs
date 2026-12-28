//! The Change cover sheet of a library release or a candidate.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{text, BridgeCoverKey};
use bae_gpui_bae_kit_services::{ImageCore, ImportAnswer};
use bae_gpui_bae_kit_views::{EntitySheet, Presentations, WindowAction};
use bae_gpui_components::{GpuiSheet, SheetLayout};
use bae_gpui_services::cover_gallery_state::{CoverGalleryOwner, CoverGalleryState};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Pixels,
    Styled, Subscription, Window,
};

use crate::{
    cover_picker_state::{CoverPickerState, CoverSaved},
    gpui_cover_gallery::{CoverActions, FindRelease, GpuiCoverGallery, SaveCover},
    CoverServices,
};

/// The sheet's size in a window that holds it.
const WIDTH: Pixels = px(1100.);
const HEIGHT: Pixels = px(820.);

/// Whose cover the sheet changes, and what it calls.
pub struct CoverSheetParts {
    pub owner: CoverGalleryOwner,
    /// Looks the catalogs up for their pictures.
    pub refresh: Rc<dyn Fn() -> ImportAnswer<()>>,
    pub find_release: Option<FindRelease>,
    /// The picture the sheet opens on, with the lightbox up once a picture arrives.
    pub opens_on: Option<BridgeCoverKey>,
    pub save: SaveCover,
}

/// The pictures that could be the owner's cover, in a sheet over its window, which closes when
/// a save goes through. A save runs on after the sheet closes, and one that fails then says why
/// in the app's alert.
pub struct GpuiAlbumChangeCover<H> {
    services: CoverServices<H>,
    gallery: Entity<GpuiCoverGallery<H>>,
    picker: Entity<CoverPickerState>,
    presented: Option<EntitySheet>,
    /// Waits for a picture, to open the lightbox the caller asked for.
    awaits_lightbox: Option<Subscription>,
}

impl<H: ImageCore> GpuiAlbumChangeCover<H> {
    /// Show the sheet over the window `stack` opens its sheets over.
    pub fn open(
        stack: &Entity<Presentations>,
        services: CoverServices<H>,
        parts: CoverSheetParts,
        window: &mut Window,
        cx: &mut App,
    ) {
        let CoverSheetParts { owner, refresh, find_release, opens_on, save } = parts;
        let opens_lightbox = opens_on.is_some();
        let covers = cx.new(|cx| {
            let cancel_failed = services.cancel_failed.clone();
            let report_bug = services.lightbox.bug_report();
            CoverGalleryState::new(
                owner,
                opens_on,
                move || refresh(),
                services.lightbox.strings().clone(),
                services.unanswered.clone(),
                move |error| cancel_failed(error),
                move |bug| report_bug(bug),
                cx,
            )
        });
        let picker = cx.new(|_| {
            CoverPickerState::new(services.unanswered.clone(), services.lightbox.strings().clone())
        });
        let sheet = cx.new(|cx| {
            let done = cx.weak_entity();
            let done: WindowAction = Rc::new(move |window, cx| {
                // A released sheet has closed.
                done.update_unless_released(cx, |sheet: &mut Self, cx| sheet.close(window, cx));
            });
            // The search that finds a release stands where this sheet is, so the sheet closes first.
            let find_release = find_release.map(|FindRelease { find, held }| {
                let done = done.clone();
                let close_and_find: WindowAction = Rc::new(move |window, cx| {
                    done(window, cx);
                    find(window, cx);
                });
                FindRelease { find: close_and_find, held }
            });
            let actions = CoverActions { save, find_release, done };
            let awaits_lightbox = opens_lightbox.then(|| {
                cx.observe_in(&covers, window, |sheet: &mut Self, covers, window, cx| {
                    if covers.read(cx).shows_picture() {
                        sheet.awaits_lightbox = None;
                        sheet.gallery.update(cx, |gallery, cx| gallery.open_lightbox(window, cx));
                    }
                })
            });
            let gallery = cx.new(|cx| {
                GpuiCoverGallery::new(
                    services.clone(),
                    stack.downgrade(),
                    covers,
                    picker.clone(),
                    actions,
                    GpuiCoverGallery::<H>::sections_list(),
                    cx,
                )
            });
            cx.subscribe_in(&picker, window, |sheet: &mut Self, _, _: &CoverSaved, window, cx| {
                sheet.close(window, cx);
            })
            .detach();
            let services = services.clone();
            Self { services, gallery, picker, presented: None, awaits_lightbox }
        });
        let focus = sheet.read(cx).gallery.read(cx).focus_handle();
        let presented =
            EntitySheet::open(stack, &sheet, focus, Self::face, Self::close, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    }

    /// Take the sheet away, once no save runs.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker.read(cx).is_saving() {
            return;
        }
        if let Some(presented) = &self.presented {
            presented.withdraw(window, cx);
        }
    }

    fn face(&self, _: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let strings = self.services.lightbox.strings().read(cx);
        let name = text!(strings, Localizable, "Change cover").into_owned();
        GpuiSheet {
            width: WIDTH,
            layout: SheetLayout::Fixed { height: HEIGHT, name: Some(name.into()) },
            content: div().flex_1().min_h_0().child(self.gallery.clone()).into_any_element(),
            footer: None,
            theme: self.services.lightbox.theme().read(cx).theme(),
            dimmed: covered,
        }
        .into_any_element()
    }
}
