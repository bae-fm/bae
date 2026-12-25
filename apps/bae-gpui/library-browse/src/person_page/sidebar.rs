//! The column beside a person page's rows: the page's menu over the person's links.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{SourceNamed, StatusTone},
    text,
    text_direction::TextDirection,
    theme::ThemeSpace,
    BridgeWebLink, SiteMarkKind,
};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AlertButtonRole, AlertRequest,
    GpuiMenuItem, GpuiNotice, MenuEntry, NoticeHeading, NoticeLook, NoticeRow, WindowAction,
};
use bae_gpui_components::{GpuiMoreMenu, GpuiSiteLink, GpuiSiteLinks, MoreMenuLook};
use bae_gpui_services::web_links::WebLinkError;
use gpui::{
    div, px, App, AppContext, Context, ElementId, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, Styled, WeakEntity, Window,
};

use super::{GpuiPersonPage, SIDEBAR};
use crate::{person_page_reader::PersonPageReader, LibraryPageServices, PersonPageCore};

/// The page's menu and the person's links.
pub(super) struct GpuiPersonSidebar<S: PersonPageCore, H: ImageCore> {
    services: LibraryPageServices<S, H>,
    /// The page, which the menu's choices act on.
    page: WeakEntity<GpuiPersonPage<S, H>>,
    reader: Entity<PersonPageReader>,
    /// The address of the link that the browser last did not open, until the next press.
    link_failure: Option<(String, WebLinkError)>,
    menu_focus: FocusHandle,
}

impl<S: PersonPageCore, H: ImageCore> GpuiPersonSidebar<S, H> {
    pub(super) fn new(
        services: &LibraryPageServices<S, H>,
        page: WeakEntity<GpuiPersonPage<S, H>>,
        reader: Entity<PersonPageReader>,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx: &mut Context<Self>| {
            cx.observe(&reader, |_, _, cx| cx.notify()).detach();
            cx.observe(services.pictures.strings(), |_, _, cx| cx.notify()).detach();
            cx.observe(services.pictures.theme(), |_, _, cx| cx.notify()).detach();
            Self {
                services: services.clone(),
                page,
                reader,
                link_failure: None,
                menu_focus: cx.focus_handle(),
            }
        })
    }

    /// Open a link to a site core names at once, and ask before any other.
    fn request_link(&mut self, link: BridgeWebLink, window: &mut Window, cx: &mut Context<Self>) {
        if link.opens_at_once {
            return self.open_link(&link.url, window, cx);
        }
        let sidebar = cx.weak_entity();
        let url = link.url.clone();
        let open: WindowAction = Rc::new(move |window, cx| {
            // A released sidebar has left the window, and its links with it.
            sidebar.update_unless_released(cx, |sidebar, cx| sidebar.open_link(&url, window, cx));
        });
        let strings = self.services.pictures.strings().read(cx);
        let url = link.url.as_str();
        let alert = AlertRequest::confirmation(
            text!(strings, Localizable, "Open link?").into_owned().into(),
            Some(text!(strings, Localizable, "The link goes to %@", url).into_owned().into()),
            text!(strings, Localizable, "Open").into_owned().into(),
            AlertButtonRole::Action,
            strings,
            open,
        );
        let stack = self.services.stack.clone();
        stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
    }

    /// Open `address` in the browser. A link that does not open says so under its row, and in
    /// the window's alert too while the row is off screen.
    fn open_link(&mut self, address: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.link_failure = None;
        cx.notify();
        let opened = self.services.open_address("Open a person's link", address, window, cx);
        let address = address.to_owned();
        let window = window.window_handle();
        let alert = self.services.link_failure_alert();
        // Detached: the task is the launch, which the next press and leaving the page must not
        // stop.
        cx.spawn(async move |sidebar, cx| {
            let Err(failure) = opened.await else { return };
            let on_screen = window.update(cx, |_, window, cx| {
                sidebar.update(cx, |sidebar, cx| {
                    sidebar.link_failure = Some((address, failure));
                    cx.notify();
                    // The frame on screen has the menu's focus only while it draws the sidebar,
                    // which *See all* and a page over the person's do not.
                    sidebar.menu_focus.is_rendered(window)
                })
            });
            // A closed window, a released sidebar and one that is not drawn show no row.
            if !matches!(on_screen, Ok(Ok(true))) {
                cx.update(|cx| alert(window.window_id(), failure, cx));
            }
        })
        .detach();
    }
}

impl<S: PersonPageCore, H: ImageCore> Render for GpuiPersonSidebar<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.pictures.theme().read(cx).theme();
        let strings = self.services.pictures.strings().read(cx);
        let direction = TextDirection::translated(strings);
        let more = text!(strings, Localizable, "More").into_owned();
        let edit: SharedString = text!(strings, Localizable, "Edit…").into_owned().into();
        let merge: SharedString = text!(strings, Localizable, "Merge…").into_owned().into();
        let links = self.reader.read(cx).shown_text().and_then(|text| text.links.clone());
        let mut shown = Vec::new();
        // The links up to the one that did not open, with the notice under it, then the rest.
        let mut blocks = Vec::new();
        for link in links.into_iter().flatten() {
            let sidebar = cx.weak_entity();
            let name = link.site.name(strings).into_owned().into();
            let mark = SiteMarkKind::from(link.site.clone());
            let id = ElementId::Name(link.url.clone().into());
            let failed = self.link_failure.as_ref().filter(|(url, _)| *url == link.url);
            let failure = failed.map(|(_, failure)| *failure);
            let open = Rc::new(move |window: &mut Window, cx: &mut App| {
                // A released sidebar has no link to open.
                sidebar.update_unless_released(cx, |sidebar, cx| {
                    sidebar.request_link(link.clone(), window, cx)
                });
            });
            shown.push(GpuiSiteLink { mark, name, id, open });
            if let Some(failure) = failure {
                let links = GpuiSiteLinks(std::mem::take(&mut shown)).element(theme);
                blocks.push(links.into_any_element());
                let line = NoticeHeading::Line(failure.message(strings).into_owned().into());
                let look = NoticeLook::Quiet(NoticeRow::default());
                let notice = GpuiNotice::new("person-link-failure", line, StatusTone::Danger, look);
                blocks.push(notice.element(theme, strings, cx));
            }
        }
        blocks.push(GpuiSiteLinks(shown).element(theme).into_any_element());
        let page = self.page.clone();
        let menu = GpuiMoreMenu {
            control: Control::new("person-more", more, &self.menu_focus),
            look: MoreMenuLook::Plain,
            concealed: false,
            entries: Rc::new(move |_| {
                let (on_edit, on_merge) = (page.clone(), page.clone());
                vec![
                    MenuEntry::Item(GpuiMenuItem::new(edit.clone(), move |window, cx| {
                        // A released page has no person to edit.
                        on_edit.update_unless_released(cx, |page, cx| page.edit(window, cx));
                    })),
                    MenuEntry::Item(GpuiMenuItem::new(merge.clone(), move |window, cx| {
                        // A released page has no person to merge.
                        on_merge.update_unless_released(cx, |page, cx| page.merge(window, cx));
                    })),
                ]
            }),
            stack: self.services.stack.clone(),
            theme,
        };
        div()
            .w(SIDEBAR)
            .tab_group()
            .tab_index(0)
            .child(direction.inset_trailing(div().absolute().top(px(-6.)), px(0.)).child(menu))
            .child(div().flex().flex_col().gap(ThemeSpace::INLINE).children(blocks))
    }
}
