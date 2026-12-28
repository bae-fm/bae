//! What the Details sheet shows: the release's cover and its catalogs' links at
//! the left, the album's head with the release's lines over the credits at the
//! right, and Done in the top corner. The sheet lists no files.

use std::rc::Rc;

use bae_gpui_album_tracks::{read_failure, OpenLink, OpenWork};
use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::DisplayError,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
    BridgeReleaseDetails, SiteMarkKind,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::labelled_image, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, GpuiButton, NoticeDetails, WindowAction,
};
use bae_gpui_components::{
    Artwork, GpuiDiscogsDataNotice, GpuiSiteLink, GpuiSiteLinks, OpenWebPage,
};
use gpui::{
    div, px, AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{details_credits::GpuiDetailsCredits, DrawPicture, GpuiAlbumHeader, HeaderUnder};

/// The left column's width, and the cover's side.
const SIDE: Pixels = px(300.);

/// A read of the release that failed.
pub struct FailedDetails<'a> {
    pub error: &'a DisplayError,
    /// The way into the error's causes, when it has any.
    pub causes: Option<NoticeDetails>,
}

pub struct GpuiReleaseDetails<'a> {
    /// The release as its read last returned it, or the failed read; none
    /// before it answered.
    pub answer: Option<Result<&'a BridgeReleaseDetails, FailedDetails<'a>>>,
    /// Open the page of a person the sheet names.
    pub open_link: OpenLink,
    pub open_work: OpenWork,
    /// Open a catalog's page, or the page with the release's Discogs data.
    pub open_web_page: OpenWebPage,
    pub done: WindowAction,
    pub done_focus: &'a FocusHandle,
    pub theme: GpuiTheme,
}

impl GpuiReleaseDetails<'_> {
    pub fn element(
        self,
        picture: &mut DrawPicture,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { answer, open_link, open_work, open_web_page, done, done_focus, theme } = self;
        let content = match answer {
            None => None,
            Some(Ok(details)) => Some(
                Content { details, open_link, open_work, open_web_page, theme }
                    .element(picture, strings, window, cx),
            ),
            Some(Err(FailedDetails { error, causes })) => {
                let notice = read_failure("release-details-failure", error, causes);
                Some(notice.element(theme, strings.read(cx), cx))
            }
        };
        let words = strings.read(cx);
        let label = SharedString::from(text!(words, Localizable, "Done").into_owned());
        let corner = TextDirection::translated(words)
            .inset_trailing(div().absolute().top(ThemeSpace::PAGE), ThemeSpace::PAGE);
        let done =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("release-details-done", label, done_focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| done(window, cx),
                    cx,
                );
        // Done comes after the content, so it is the last thing a reader
        // reaches.
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .children(content)
            .child(corner.child(done))
            .into_any_element()
    }
}

struct Content<'a> {
    details: &'a BridgeReleaseDetails,
    open_link: OpenLink,
    open_work: OpenWork,
    open_web_page: OpenWebPage,
    theme: GpuiTheme,
}

impl Content<'_> {
    fn element(
        self,
        picture: &mut DrawPicture,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { details, open_link, open_work, open_web_page, theme } = self;
        let links = details.head.catalogs.iter().flatten().map(|record| {
            let name = SharedString::from(bridge_catalog_name(record.catalog));
            let open = open_web_page.clone();
            let url = record.url.clone();
            GpuiSiteLink {
                mark: SiteMarkKind::from(record.catalog),
                id: ElementId::from((ElementId::from("release-details-catalog"), name.clone())),
                name,
                open: Rc::new(move |window, cx| open(url.clone(), window, cx)),
            }
        });
        let credits = GpuiDetailsCredits {
            sections: &details.credit_sections,
            open_link: open_link.clone(),
            open_work,
            theme,
        };
        // The pictures and the credits' rows take the window while they are
        // worded, so they borrow the strings rather than read them from it.
        let (cover, sections) = strings.update(cx, |words, cx| {
            let cover = picture(
                "release-details-cover".into(),
                details.cover.as_ref(),
                Artwork::square(SIDE, theme),
                words,
                window,
                cx,
            );
            // A picture that is missing names itself.
            let cover = match details.cover {
                Some(_) => {
                    let name = text!(words, Localizable, "Cover").into_owned();
                    labelled_image("release-details-cover-name", name.into(), cover, cx)
                }
                None => cover,
            };
            (cover, credits.sections(picture, words, window, cx))
        });
        let side = div()
            .flex_none()
            .w(SIDE)
            .flex()
            .flex_col()
            .gap(ThemeSpace::SECTION)
            .child(div().size(SIDE).child(cover))
            .child(GpuiSiteLinks(links.collect()).element(theme))
            .children(details.head.discogs_page.clone().map(|page| GpuiDiscogsDataNotice {
                id: "release-details-discogs-data-notice".into(),
                page,
                on_stage: false,
                theme,
                open: open_web_page,
            }));
        let head = GpuiAlbumHeader {
            title: &details.title,
            artists: &details.artist_line,
            year: details.head.year,
            open_artist: open_link.clone(),
            under: HeaderUnder::Details(&details.head),
        }
        .element(theme, strings, window, cx);
        let main = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::SECTION)
            // The head stands lower than Done's top.
            .child(div().pt(ThemeSpace::RELATED).child(head))
            .children(sections);
        div()
            .id("release-details-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(ThemeSpace::PAGE)
                    .p(ThemeSpace::PAGE)
                    .child(side)
                    .child(main),
            )
            .into_any_element()
    }
}
