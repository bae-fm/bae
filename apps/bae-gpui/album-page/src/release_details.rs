//! What the Details sheet shows: the release's cover and its catalogs' links at
//! the left, the album's head with the release's lines over the credits at the
//! right, and Done in the top corner. The sheet lists no files.

use std::rc::Rc;

use bae_gpui_album_tracks::{OpenLink, OpenWork};
use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
    BridgeReleaseDetails, SiteMarkKind,
};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, GpuiButton, GpuiNotice, NoticeDetails, NoticeHeading,
    NoticeLook, WindowAction,
};
use bae_gpui_components::{Artwork, GpuiSiteLink, GpuiSiteLinks, OpenRecord};
use gpui::{
    div, px, AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{details_credits::GpuiDetailsCredits, DrawPicture, GpuiAlbumHeader, HeaderUnder};

/// The left column's width, and the cover's side.
const SIDE: Pixels = px(300.);

pub struct GpuiReleaseDetails<'a> {
    /// The release as its read last returned it, or why the read failed; none
    /// before it answered.
    pub answer: Option<Result<&'a BridgeReleaseDetails, &'a DisplayError>>,
    /// The failed read's way into its causes.
    pub error_details: Option<NoticeDetails>,
    /// Open the page of a person the sheet names.
    pub open_link: OpenLink,
    pub open_work: OpenWork,
    /// Open a catalog's page.
    pub open_record: OpenRecord,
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
        let Self {
            answer,
            error_details,
            open_link,
            open_work,
            open_record,
            done,
            done_focus,
            theme,
        } = self;
        let content = match answer {
            None => None,
            Some(Ok(details)) => Some(
                Content { details, open_link, open_work, open_record, theme }
                    .element(picture, strings, window, cx),
            ),
            Some(Err(error)) => {
                let mut notice = GpuiNotice::new(
                    "release-details-failure",
                    NoticeHeading::Line(error.line.clone().into()),
                    StatusTone::Danger,
                    NoticeLook::Centered(Default::default()),
                );
                notice.details = error_details;
                Some(notice.element(theme, strings.read(cx), cx))
            }
        };
        let words = strings.read(cx);
        let label = SharedString::from(text!(words, Localizable, "Done").into_owned());
        let corner = div().absolute().top(ThemeSpace::PAGE);
        let corner = if TextDirection::translated(words).is_rtl() {
            corner.left(ThemeSpace::PAGE)
        } else {
            corner.right(ThemeSpace::PAGE)
        };
        let done = GpuiButton::default().element(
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
    open_record: OpenRecord,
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
        let Self { details, open_link, open_work, open_record, theme } = self;
        let direction = TextDirection::translated(strings.read(cx));
        let links = details.head.catalogs.iter().flatten().map(|record| {
            let name = SharedString::from(bridge_catalog_name(record.catalog));
            let open = open_record.clone();
            let page = record.clone();
            GpuiSiteLink {
                mark: SiteMarkKind::from(record.catalog),
                id: ElementId::from((ElementId::from("release-details-catalog"), name.clone())),
                name,
                open: Rc::new(move |window, cx| open(&page, window, cx)),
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
            (cover, credits.sections(picture, words, window, cx))
        });
        let side = div()
            .flex_none()
            .w(SIDE)
            .flex()
            .flex_col()
            .gap(ThemeSpace::SECTION)
            .child(div().size(SIDE).child(cover))
            .child(GpuiSiteLinks(links.collect()).element(theme, direction));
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
                direction
                    .row(div())
                    .items_start()
                    .gap(ThemeSpace::PAGE)
                    .p(ThemeSpace::PAGE)
                    .child(side)
                    .child(main),
            )
            .into_any_element()
    }
}
