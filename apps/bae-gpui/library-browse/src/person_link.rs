//! The sheet *Link <catalog>…* opens over the person editor.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::SourceNamed,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCatalogSearchState, BridgeLookupCatalog,
};
use bae_gpui_bae_kit_services::{AsyncSubscriptionReader, ImageCore, PersonSources, PersonWrites};
use bae_gpui_bae_kit_store::ScreenSubscription;
use bae_gpui_bae_kit_views::{
    control::Control, search_failure, shot_elements::shown_text,
    view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    EntitySheet, GpuiButton, GpuiSpinner, Presentations, WindowAction,
};
use bae_gpui_components::{
    GpuiDiscogsDataNotice, GpuiProgressContainer, GpuiSheet, GpuiSheetFooter, OpenWebPage,
    SheetHeading, SheetLayout,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_picture_gallery::PictureServices;
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::{catalog_matches::GpuiCatalogMatches, sheet_write::run_sheet_write};

const WIDTH: Pixels = px(480.);
/// The tallest the matches draw before they scroll.
const RESULTS_HEIGHT: Pixels = px(260.);

/// A field with the person's name, the artists a catalog lists under it, Discogs' data notice
/// under Discogs' matches, and *Link*, which links the person to the one picked.
pub(crate) struct GpuiLibraryPersonLink<S, H> {
    services: PictureServices<S, H>,
    stack: Entity<Presentations>,
    person_id: String,
    catalog: BridgeLookupCatalog,
    name: Entity<TextEditor>,
    search: AsyncSubscriptionReader<BridgeCatalogSearchState>,
    /// The match the person clicked, until the search starts again.
    picked: Option<String>,
    linking: bool,
    /// Whether the running link waits on a busy MusicBrainz, as `link_wait` reads it.
    link_waits: bool,
    link_wait: ScreenSubscription,
    /// The line that says MusicBrainz is busy, as it keeps the search or the link waiting.
    busy: Entity<GpuiProgressContainer>,
    presented: Option<EntitySheet>,
    cancel: FocusHandle,
    link: FocusHandle,
    /// Opens the page of the matches' Discogs data notice.
    open_web_page: OpenWebPage,
    _name_events: Subscription,
}

impl<S: PersonSources + PersonWrites, H: ImageCore> GpuiLibraryPersonLink<S, H> {
    /// Open the sheet over the window, and search `catalog` for `person_name`.
    pub(crate) fn present(
        services: PictureServices<S, H>,
        stack: Entity<Presentations>,
        person_id: String,
        person_name: String,
        catalog: BridgeLookupCatalog,
        open_web_page: OpenWebPage,
        window: &mut Window,
        cx: &mut App,
    ) {
        let sheet = cx.new(|cx| {
            let stack = stack.clone();
            Self::new(services, stack, person_id, person_name, catalog, open_web_page, window, cx)
        });
        let name = sheet.read(cx).name.clone();
        let focus = name.focus_handle(cx);
        let presented =
            EntitySheet::open(&stack, &sheet, focus, Self::face, Self::close, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
        // Typing another name to search for replaces the person's.
        name.update(cx, |name, cx| name.focus_and_select(window, cx));
    }

    fn new(
        services: PictureServices<S, H>,
        stack: Entity<Presentations>,
        person_id: String,
        person_name: String,
        catalog: BridgeLookupCatalog,
        open_web_page: OpenWebPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(services.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(services.theme(), |_, _, cx| cx.notify()).detach();
        let strings = services.strings().read(cx);
        let label: SharedString = text!(strings, Localizable, "Name").into_owned().into();
        let options = EditorOptions {
            id: "person-link-name".into(),
            label: label.clone(),
            placeholder: label,
            input: InputKind::Text,
        };
        let name = BoxedField::editor(
            options,
            person_name,
            services.strings().clone(),
            services.theme().clone(),
            window,
            cx,
        );
        name.update(cx, |name, _| {
            name.set_submit_handler();
            name.set_escape_handler();
        });
        let events = cx.subscribe_in(&name, window, |sheet, _, event, window, cx| match event {
            // A search beside a running link would wait as it does and say so again.
            EditorEvent::Submitted if !sheet.linking => sheet.start_search(cx),
            EditorEvent::Submitted => {}
            EditorEvent::Escaped => sheet.close(window, cx),
            EditorEvent::Edited { .. } | EditorEvent::Blurred => {}
        });
        let busy = GpuiProgressContainer::musicbrainz_busy(
            services.strings().clone(),
            services.theme().clone(),
            cx,
        );
        let mut sheet = Self {
            services,
            stack,
            person_id,
            catalog,
            name,
            search: AsyncSubscriptionReader::default(),
            picked: None,
            linking: false,
            link_waits: false,
            link_wait: ScreenSubscription::default(),
            busy,
            presented: None,
            cancel: cx.focus_handle(),
            link: cx.focus_handle(),
            open_web_page,
            _name_events: events,
        };
        sheet.start_search(cx);
        sheet
    }

    fn start_search(&mut self, cx: &mut Context<Self>) {
        self.picked = None;
        cx.notify();
        let name = self.name.read(cx).text().to_owned();
        self.search.open(
            self.services.people().clone().catalog_artist_search(self.catalog, name),
            self.services.unanswered(),
            cx,
            |sheet: &mut Self| &mut sheet.search,
            // The results' place shows the failure.
            |_, _, cx| cx.notify(),
            self.services.cancel_failed(),
        );
    }

    /// The record *Link* links: the one the person clicked, or the one core selects before they
    /// pick.
    fn selected(&self) -> Option<&String> {
        let Ok(BridgeCatalogSearchState::Found { selected_record_id, .. }) =
            self.search.answer()?
        else {
            return None;
        };
        self.picked.as_ref().or(selected_record_id.as_ref())
    }

    /// Link the person to the selected record and close. A link that fails keeps the sheet and
    /// shows why, also after the sheet closed.
    fn link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(record_id) = self.selected().cloned() else { return };
        if self.linking {
            return;
        }
        self.linking = true;
        cx.notify();
        let people = self.services.people().clone();
        let (link, waits) = people.person_record_link();
        self.link_wait.start_value(
            waits,
            self.services.unanswered(),
            cx,
            |sheet: &mut Self| &mut sheet.link_waits,
            Rc::new(self.services.cancel_failed()),
        );
        let write = people.link_person_catalog_record(
            self.person_id.clone(),
            self.catalog,
            record_id,
            link,
        );
        run_sheet_write(
            &self.services,
            "Link a catalog record",
            write,
            Self::close,
            |sheet: &mut Self, cx| {
                sheet.linking = false;
                drop(sheet.link_wait.stop());
                sheet.link_waits = false;
                cx.notify();
            },
            window,
            cx,
        );
    }

    /// *Cancel*, Escape and a finished link, which leave a write that is running.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = self.presented.take() {
            presented.withdraw(window, cx);
        }
    }

    fn face(&self, sheet: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let strings = self.services.strings().read(cx);
        let theme = self.services.theme().read(cx).theme();
        let catalog = self.catalog.name(strings);
        let title = text!(strings, Localizable, "Link %@", catalog).into_owned().into();
        let weak = sheet.downgrade();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "person-link-cancel",
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // A released sheet has closed.
                        weak.update_unless_released(cx, |sheet, cx| sheet.close(window, cx));
                    },
                    cx,
                );
        let weak = sheet.downgrade();
        let link = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new(
                    "person-link-confirm",
                    text!(strings, Localizable, "Link").into_owned(),
                    &self.link,
                )
                .enabled(self.selected().is_some() && !self.linking),
                theme,
                ButtonAction::Default,
                move |window, cx| {
                    // A released sheet has closed.
                    weak.update_unless_released(cx, |sheet, cx| sheet.link(window, cx));
                },
                cx,
            );
        let footer = GpuiSheetFooter { leading: Vec::new(), trailing: vec![cancel, link] };
        GpuiSheet {
            width: WIDTH,
            layout: SheetLayout::Content(Some(SheetHeading { title, message: None })),
            content: sheet.clone().into_any_element(),
            footer: Some(footer.into_any_element()),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }

    /// Discogs' data notice, which opens the search page that has the matches Discogs found.
    fn discogs_data_notice(&self, cx: &App) -> Option<AnyElement> {
        let Ok(BridgeCatalogSearchState::Found { discogs_page, .. }) = self.search.answer()? else {
            return None;
        };
        let notice = GpuiDiscogsDataNotice {
            id: "person-link-discogs-data-notice".into(),
            page: discogs_page.clone()?,
            on_stage: false,
            theme: self.services.theme().read(cx).theme(),
            open: self.open_web_page.clone(),
        };
        Some(notice.into_any_element())
    }

    /// The matches' place: a spinner while the catalog searches, saying that MusicBrainz is busy
    /// while it keeps the search waiting, the artists it found, or why it found none.
    fn results(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let theme = self.services.theme().read(cx).theme();
        let strings = self.services.strings();
        let line = |words: SharedString, cx: &App| {
            GpuiThemeTextStyle::BODY
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(words, cx))
                .into_any_element()
        };
        match self.search.answer() {
            Some(Err(error)) => {
                let id = "person-link-failure";
                search_failure(id, error, &self.stack, strings, theme, window, cx)
            }
            None | Some(Ok(BridgeCatalogSearchState::Searching { musicbrainz_busy: false })) => {
                Some(GpuiSpinner::unnamed(strings.read(cx), theme).into_any_element())
            }
            Some(Ok(BridgeCatalogSearchState::Searching { musicbrainz_busy: true })) => {
                Some(self.busy.clone().into_any_element())
            }
            Some(Ok(BridgeCatalogSearchState::Found { matches, .. })) => {
                let sheet = cx.weak_entity();
                let pick = Rc::new(move |id: &str, _: &mut Window, cx: &mut App| {
                    let id = id.to_owned();
                    // A released sheet has no match to pick.
                    sheet.update_unless_released(cx, |sheet, cx| {
                        sheet.picked = Some(id);
                        cx.notify();
                    });
                });
                Some(
                    GpuiCatalogMatches {
                        matches: matches.clone(),
                        selected: self.selected().cloned(),
                        pick,
                        strings: strings.clone(),
                        theme,
                    }
                    .into_any_element(),
                )
            }
            Some(Ok(BridgeCatalogSearchState::NeedsKey)) => {
                let words = text!(strings.read(cx), Localizable, "Needs a key").into_owned();
                Some(line(words.into(), cx))
            }
            Some(Ok(BridgeCatalogSearchState::Unreachable)) => {
                let words = text!(strings.read(cx), Localizable, "Cannot be reached").into_owned();
                Some(line(words.into(), cx))
            }
        }
    }
}

impl<S: PersonSources + PersonWrites, H: ImageCore> Render for GpuiLibraryPersonLink<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let results = self.results(window, cx);
        let busy = self.link_waits.then(|| self.busy.clone());
        let notice = self.discogs_data_notice(cx);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(self.name.clone())
            .child(
                div()
                    .id("person-link-results")
                    .max_h(RESULTS_HEIGHT)
                    .overflow_y_scroll()
                    .children(results),
            )
            .children(busy)
            .children(notice)
    }
}
