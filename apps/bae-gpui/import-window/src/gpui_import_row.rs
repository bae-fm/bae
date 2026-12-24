//! One found, imported or skipped folder of the import list.
//!
//! A row renders what the list's query delivers for it. A running import's bar and an upload's
//! bar follow their streams in a view of their own, so a new share renders that line and leaves
//! the other rows alone.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeSpace,
    },
    BridgeIdentifyingStep, BridgeImportStep, BridgeTriageRow, BridgeTriageRowStatus,
    BridgeTriageStateLine, BridgeUploadActivity,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol},
    shot_elements::labelled_image,
    spoken_row_name,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, ContextMenu, GpuiMenuItem, GpuiSpinner, MenuEntry, MenuLines, StatusChip,
};
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_release_editing::{
    GpuiImportReleaseSummary, ImportReleaseSummary, ImportReleaseSummaryStyle,
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, AnyView, App, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Subscription, Window,
};

use crate::{
    candidate_action_menu_items::candidate_action_menu_items,
    import_candidate_table_layout::{line_height, ImportCandidateTableLayout},
    import_list_row_layout::{ImportFolderNameLine, ImportListRowLayout, ImportRowStateText},
    import_row_reading::{imported_release, read_from_record, reading_album},
    ImportListEntryActions, ImportListRowEnvironment,
};

/// The square a wait mark draws in, and the size of the identifying spinner.
const MARK: Pixels = px(12.);

/// What the line of a row that shows a bar follows.
#[derive(Clone, PartialEq)]
enum Followed {
    Import { key: Vec<u8>, step: BridgeImportStep },
    Upload { release_id: String },
}

struct FollowedLine {
    followed: Followed,
    view: Entity<GpuiProgressContainer>,
}

pub struct GpuiImportRow<H> {
    environment: ImportListRowEnvironment<H>,
    actions: ImportListEntryActions,
    row: BridgeTriageRow,
    /// Listed under a folder group's header.
    grouped: bool,
    selected: bool,
    line: Option<FollowedLine>,
    focus: FocusHandle,
    anchor: AnchorBounds,
    _subscriptions: [Subscription; 2],
}

impl<H: ImageCore> GpuiImportRow<H> {
    pub fn new(
        environment: ImportListRowEnvironment<H>,
        actions: ImportListEntryActions,
        row: BridgeTriageRow,
        grouped: bool,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let theme = cx.observe(&environment.theme, |_, _, cx| cx.notify());
        let language = cx.observe(&environment.strings, |_, _, cx| cx.notify());
        let mut view = Self {
            environment,
            actions,
            row,
            grouped,
            selected,
            line: None,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            _subscriptions: [theme, language],
        };
        view.follow_line(cx);
        view
    }

    /// Show the row as the list delivers it again.
    pub fn show(
        &mut self,
        row: BridgeTriageRow,
        grouped: bool,
        selected: bool,
        cx: &mut Context<Self>,
    ) {
        if self.row == row && self.grouped == grouped && self.selected == selected {
            return;
        }
        self.row = row;
        self.grouped = grouped;
        self.selected = selected;
        self.follow_line(cx);
        cx.notify();
    }

    /// The row's height, which the table gives its place.
    pub fn height(&self) -> Pixels {
        ImportCandidateTableLayout::height_for_row(&self.row)
    }

    /// Follow what the row's bar shows now. A line that goes on following the same import or
    /// release keeps its bar.
    fn follow_line(&mut self, cx: &mut Context<Self>) {
        let followed = match &self.row.live.status {
            Some(BridgeTriageRowStatus::Line {
                line: BridgeTriageStateLine::Importing { step },
            }) => Followed::Import { key: self.row.candidate_key.clone(), step: step.clone() },
            Some(BridgeTriageRowStatus::Line {
                line: BridgeTriageStateLine::Uploading { release_id },
            }) => Followed::Upload { release_id: release_id.clone() },
            Some(
                BridgeTriageRowStatus::QueuedToImport
                | BridgeTriageRowStatus::Line {
                    line:
                        BridgeTriageStateLine::QueuedToUpload | BridgeTriageStateLine::Error { .. },
                },
            )
            | None => {
                self.line = None;
                return;
            }
        };
        if self.line.as_ref().is_some_and(|line| line.followed == followed) {
            return;
        }
        let view = match &followed {
            Followed::Import { key, step } => match self.line.take() {
                Some(FollowedLine { followed: Followed::Import { .. }, view }) => {
                    self.environment.follow_import_line(&view, key, step, cx);
                    view
                }
                Some(FollowedLine { followed: Followed::Upload { .. }, .. }) | None => {
                    self.environment.import_line(key, step, cx)
                }
            },
            Followed::Upload { release_id } => self.environment.upload_line(release_id, cx),
        };
        self.line = Some(FollowedLine { followed, view });
    }

    /// The words of the state line that has no bar.
    fn state_text(&self, strings: &Strings) -> Option<SharedString> {
        match &self.row.live.status {
            Some(BridgeTriageRowStatus::Line { line: BridgeTriageStateLine::QueuedToUpload }) => {
                Some(BridgeUploadActivity::Queued.text(strings).into())
            }
            Some(BridgeTriageRowStatus::Line { line: BridgeTriageStateLine::Error { .. } }) => {
                Some(text!(strings, Core, "core.error.category.internal").into_owned().into())
            }
            Some(
                BridgeTriageRowStatus::QueuedToImport
                | BridgeTriageRowStatus::Line {
                    line:
                        BridgeTriageStateLine::Importing { .. }
                        | BridgeTriageStateLine::Uploading { .. },
                },
            )
            | None => None,
        }
    }

    fn badge_text(&self, strings: &Strings) -> Option<SharedString> {
        self.row.live.badge.map(|badge| badge.says.text(strings).into())
    }

    /// The row's words as a screen reader hears them: its release or folder, its state, and its
    /// badge or that a lookup runs. Its other marks and its bar name themselves.
    fn spoken_name(&self, strings: &Strings) -> SharedString {
        let release = reading_album(&self.row.reading)
            .map(|album| ImportReleaseSummary::from_album(album, strings));
        let (title, artist) = match release {
            Some(release) => (
                Some(release.title.map_or_else(
                    || text!(strings, Localizable, "Album title").into_owned().into(),
                    SharedString::from,
                )),
                release.artist.map(SharedString::from),
            ),
            None => (Some(self.row.folder_name.clone().into()), None),
        };
        let state = self.state_text(strings);
        let badge = self.badge_text(strings);
        // The spinner's own name says only that something loads.
        let identifying = (self.row.live.badge.is_none()
            && self.row.live.identifying == Some(BridgeIdentifyingStep::Running))
        .then(|| identifying_words(strings));
        let words = [&title, &artist, &state, &badge, &identifying];
        spoken_row_name(words.map(Option::as_ref), strings)
    }

    /// The arrow a title has when its facts were read from a catalog record, and an empty box of
    /// its size when they were not, so the title's line keeps its width.
    fn record_arrow(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let side = GpuiThemeIcon::MEDIUM.symbol_size();
        let place = div().flex_none().w(side);
        if !read_from_record(&self.row.reading) {
            return place.into_any_element();
        }
        let color = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        place
            .h(side)
            .child(labelled_image(
                "identified-glyph",
                text!(strings, Core, "core.identity.identified").into_owned().into(),
                symbol("north_east.svg", side, color),
                cx,
            ))
            .into_any_element()
    }

    fn meta(
        &self,
        theme: GpuiTheme,
        strings: &Strings,
        direction: TextDirection,
        cx: &App,
    ) -> AnyElement {
        let heading = match reading_album(&self.row.reading) {
            Some(album) => GpuiImportReleaseSummary {
                id: "summary".into(),
                summary: ImportReleaseSummary::from_album(album, strings),
                style: ImportReleaseSummaryStyle::Sidebar,
                title_accessory: Some(self.record_arrow(theme, strings, cx)),
                theme,
            }
            .element(strings, cx),
            None => {
                ImportFolderNameLine { folder_name: self.row.folder_name.clone().into(), theme }
                    .element(direction, cx)
                    .into_any_element()
            }
        };
        let bar = self.line.as_ref().map(|line| {
            let size =
                StyleRefinement::default().w_full().h(line_height(GpuiThemeTextStyle::DETAIL));
            AnyView::from(line.view.clone()).cached(size).into_any_element()
        });
        let state = self
            .state_text(strings)
            .map(|text| ImportRowStateText { text, theme }.element(cx).into_any_element());
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(heading)
            .children(bar)
            .children(state)
            .into_any_element()
    }

    /// The badge of a row that waits on the person, or what runs for the candidate.
    fn trailing(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Option<AnyElement> {
        if let Some(badge) = self.row.live.badge {
            let chip = StatusChip {
                label: badge.says.text(strings).into(),
                tone: badge.tone.into(),
                icon: None,
                solid: false,
            };
            return Some(chip.element(theme, strings, cx));
        }
        match self.row.live.identifying {
            Some(BridgeIdentifyingStep::Queued) => {
                let label = text!(strings, Localizable, "Queued to identify").into_owned().into();
                Some(wait_mark(label, theme, cx))
            }
            Some(BridgeIdentifyingStep::Running) => Some(
                div()
                    .id("identifying")
                    .tooltip(help_tip(identifying_words(strings), theme))
                    .child(GpuiSpinner::unnamed(strings, theme).sized(MARK))
                    .into_any_element(),
            ),
            None => matches!(self.row.live.status, Some(BridgeTriageRowStatus::QueuedToImport))
                .then(|| {
                    let label = text!(strings, Localizable, "Queued to import").into_owned().into();
                    wait_mark(label, theme, cx)
                }),
        }
    }

    /// The row's menu: what a Done row opens in the library, then what core offers.
    fn menu_entries(&self) -> MenuLines {
        let row = self.row.clone();
        let actions = self.actions.clone();
        let strings = self.environment.strings.clone();
        Rc::new(move |cx| {
            let menu = (actions.menu_offers)(&row, cx);
            let strings = strings.read(cx);
            let offered = candidate_action_menu_items(menu, &actions.perform, strings);
            let Some(release) = imported_release(&row) else {
                return offered;
            };
            let (release, show) = (release.clone(), actions.show_in_library.clone());
            let title = text!(strings, Localizable, "Show in library").into_owned();
            let mut entries = vec![MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
                show(&release, window, cx);
            }))];
            if !offered.is_empty() {
                entries.push(MenuEntry::Divider);
            }
            entries.extend(offered);
            entries
        })
    }
}

fn identifying_words(strings: &Strings) -> SharedString {
    text!(strings, Localizable, "Identifying…").into_owned().into()
}

/// The mark of a lookup or an import that waits its turn.
fn wait_mark(label: SharedString, theme: GpuiTheme, cx: &App) -> AnyElement {
    let color = theme.color(GpuiThemeColor::TEXT_SECONDARY);
    div()
        .id("wait-mark")
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(MARK)
        .tooltip(help_tip(label.clone(), theme))
        .child(labelled_image(
            "wait-mark-glyph",
            label,
            symbol("schedule.svg", GpuiThemeIcon::SMALL.circle_symbol_size(), color),
            cx,
        ))
        .into_any_element()
}

impl<H: ImageCore> Render for GpuiImportRow<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.environment.theme.read(cx).theme();
        let source = self.row.cover.clone().map(ImageContent::from);
        let cover = self.environment.cover("cover", source, theme, window, cx);
        let strings = self.environment.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let content = ImportListRowLayout {
            cover,
            meta: self.meta(theme, strings, direction, cx),
            trailing: self.trailing(theme, strings, cx),
            grouped: self.grouped,
        }
        .element(theme, direction)
        .h(self.height())
        .when(self.selected, |row| row.bg(theme.accent().opacity(ThemeOpacity::TINT)))
        .child(self.anchor.record());
        let row = content
            .id("import-row")
            .track_focus(&self.focus)
            .role(Role::ListItem)
            .aria_label(self.spoken_name(strings))
            .aria_selected(self.selected);
        ContextMenu {
            stack: self.environment.menus.clone(),
            focus: self.focus.clone(),
            anchor: self.anchor.clone(),
            entries: self.menu_entries(),
        }
        .attach(row)
    }
}
