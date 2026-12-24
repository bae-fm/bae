//! The folders a person chooses an empty one from for a Dropbox or OneDrive library.

use std::ops::Range;

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeStorageFolder,
};
use bae_gpui_bae_kit_services::{StorageFolderBrowser, StorageFolderEvent, StorageFolderProvider};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, shot_elements::shot_text,
    view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    FailureNotice, GpuiButton, GpuiNotice, GpuiRow, NoticeHeading, NoticeLook, NoticeRow,
    Presentations, RowPress, RowPressKind, ROW_HEIGHT,
};
use bae_gpui_components::{BoxRow, FieldRowLabel, GpuiBox, GpuiFieldRow, GpuiTextField, LineCut};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, uniform_list, AnyElement, App, Context, ElementId, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ListSizingBehavior, ParentElement, Render, Role,
    ScrollStrategy, SharedString, StatefulInteractiveElement, Styled, Subscription,
    UniformListScrollHandle, WeakEntity, Window,
};

/// The rows the list shows at once, past which it scrolls.
const VISIBLE_ROWS: f32 = 6.;

/// The line over the folders, where the person is when folders open into
/// others, the folders to choose from, the name field of a new one, and what
/// stopped the last call. A press on a folder chooses it, and on OneDrive its
/// chevron opens it. The browser makes the calls, so a caller that shows the
/// sheet's *New folder…* and *Look again* asks the picker for the first and the
/// browser for the second.
pub struct GpuiFolderPicker {
    browser: Entity<StorageFolderBrowser>,
    /// The name field of a new folder, while the person names one.
    naming: Option<Naming>,
    scroll: UniformListScrollHandle,
    presentations: WeakEntity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// The picker's own focus, which takes the keys as the name field leaves.
    focus: FocusHandle,
    up: FocusHandle,
    create: FocusHandle,
    /// The focus of a failure's *Details*.
    details_focus: FocusHandle,
    _changed: Subscription,
    /// What the provider's answers do to the list and the keys, until the caller leaves the
    /// picker's page.
    answered: Option<Subscription>,
}

struct Naming {
    name: Entity<TextEditor>,
    _typing: Subscription,
}

impl GpuiFolderPicker {
    pub fn new(
        browser: Entity<StorageFolderBrowser>,
        presentations: WeakEntity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let changed = cx.observe(&browser, |_, _, cx| cx.notify());
        let answered =
            cx.subscribe_in(&browser, window, |picker, browser, event, window, cx| match event {
                StorageFolderEvent::Listed => {
                    picker.scroll.scroll_to_item(0, ScrollStrategy::Top);
                    picker.keep_keys(window, cx);
                }
                StorageFolderEvent::MadeFolder => {
                    let listing = browser.read(cx).listing().expect("a made folder is listed");
                    let made = listing.folders.len() - 1;
                    picker.scroll.scroll_to_item(made, ScrollStrategy::Bottom);
                    picker.stop_naming(window, cx);
                }
                // The name is still the person's to change, so its field takes the keys again.
                StorageFolderEvent::MakeFailed => {
                    if let Some(naming) = &picker.naming {
                        naming.name.focus_handle(cx).focus(window, cx);
                    }
                }
            });
        Self {
            browser,
            naming: None,
            scroll: UniformListScrollHandle::new(),
            presentations,
            theme,
            strings,
            focus: cx.focus_handle().tab_stop(false),
            up: cx.focus_handle().tab_stop(true),
            create: cx.focus_handle().tab_stop(true),
            details_focus: cx.focus_handle(),
            _changed: changed,
            answered: Some(answered),
        }
    }

    /// The caller left the picker's page, which can still be on screen as it fades out. No
    /// answer of the provider scrolls its list or moves the keys from here on.
    pub(crate) fn leave(&mut self) {
        self.answered = None;
    }

    /// Whether the person is naming a new folder, while which setup waits.
    pub fn is_naming(&self) -> bool {
        self.naming.is_some()
    }

    /// Show the name field for a new folder, with the keys in it.
    pub fn start_naming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let options = EditorOptions {
            id: "folder-name".into(),
            label: text!(self.strings.read(cx), Localizable, "Folder name").into_owned().into(),
            placeholder: SharedString::default(),
            input: InputKind::Text,
        };
        let name = BoxedField::editor(options, String::new(), self.theme.clone(), window, cx);
        name.update(cx, |editor, _| {
            editor.set_submit_handler();
            editor.set_escape_handler();
        });
        let typing = cx.subscribe_in(&name, window, |picker, _, event, window, cx| match event {
            EditorEvent::Edited { .. } => cx.notify(),
            EditorEvent::Submitted => picker.create_folder(cx),
            EditorEvent::Escaped => picker.stop_naming(window, cx),
            EditorEvent::Blurred => {}
        });
        name.focus_handle(cx).focus(window, cx);
        self.naming = Some(Naming { name, _typing: typing });
        cx.notify();
    }

    fn stop_naming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.naming = None;
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// The row or *Up* that had the keys leaves with the list it opened from,
    /// so the picker takes them.
    fn keep_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        let naming = self
            .naming
            .as_ref()
            .is_some_and(|naming| naming.name.focus_handle(cx).is_focused(window));
        if !naming && self.focus.contains_focused(window, cx) {
            self.focus.focus(window, cx);
        }
    }

    fn create_folder(&mut self, cx: &mut Context<Self>) {
        let Some(naming) = &self.naming else { return };
        let name = naming.name.read(cx).text().to_owned();
        self.browser.update(cx, |browser, cx| browser.create_folder(&name, cx));
    }

    /// Where the person is: the folders above in secondary text, the one open
    /// in primary, and *Up*.
    fn path_row(
        &self,
        path: &[BridgeStorageFolder],
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (here, above) = path.split_last()?;
        let above: String = above.iter().map(|folder| format!("{} › ", folder.name)).collect();
        let strings = self.strings.read(cx);
        let trail = direction
            .row(GpuiThemeTextStyle::BODY.styled_div(true))
            .id("folder-trail")
            .role(Role::Label)
            .aria_value(SharedString::from(format!("{above}{}", here.name)))
            .min_w_0()
            .child(
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(SharedString::from(above), cx)),
            )
            .child(
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shot_text(SharedString::from(here.name.clone()), cx)),
            );
        let up = (path.len() > 1).then(|| {
            let browser = self.browser.clone();
            GpuiButton {
                kind: ButtonKind::Borderless,
                tone: ButtonTone::Neutral,
                ..Default::default()
            }
            .element(
                Control::new("folder-up", text!(strings, Localizable, "Up").into_owned(), &self.up)
                    .enabled(self.naming.is_none()),
                theme,
                ButtonAction::Press,
                move |_, cx| browser.update(cx, |browser, cx| browser.open_parent(cx)),
                cx,
            )
        });
        Some(
            direction
                .row(div())
                .w_full()
                .items_center()
                .justify_between()
                .gap(ThemeSpace::RELATED)
                .child(trail)
                .children(up)
                .into_any_element(),
        )
    }

    /// The rows the list shows, as they scroll into view.
    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = self.theme.read(cx).theme();
        let listing = self.browser.read(cx).listing().expect("the list has rows to show");
        let folders = listing.folders[range.clone()].to_vec();
        range
            .zip(folders)
            .map(|(index, folder)| {
                let row = self.row(index, &folder, theme, window, cx);
                // Every item of the list is one height, so each row has the line over
                // it, and the list's clip takes the first row's.
                let separator = GpuiBox::separator(theme, window);
                div().w_full().flex().flex_col().child(separator).child(row).into_any_element()
            })
            .collect()
    }

    /// The row of the folder at `index` of the list.
    fn row(
        &self,
        index: usize,
        folder: &BridgeStorageFolder,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let browser = self.browser.read(cx);
        let listing = browser.listing().expect("the list has rows to show");
        let last = index + 1 == listing.folders.len() && self.naming.is_none();
        let selected = browser.selected().is_some_and(|chosen| chosen.location == folder.location);
        let opens = matches!(browser.provider(), StorageFolderProvider::OneDrive { .. });
        // Two shared folders can have one name, so a row is told apart by its place in the list.
        let id = |part: &str| ElementId::from((SharedString::from(part.to_owned()), index));
        let choose_focus = kept_focus(id("folder-focus"), window, cx);
        let open_focus = opens.then(|| kept_focus(id("folder-open-focus"), window, cx));
        let strings = self.strings.read(cx);
        let mut row = GpuiRow::new(folder.name.clone());
        row.label_cut = Some(LineCut::FileName.overflow());
        row.selected = selected;
        row.corners = GpuiBox::corners(index == 0, last);
        let (browser, chosen) = (self.browser.clone(), folder.clone());
        row.press = Some(RowPress {
            kind: RowPressKind::Label { shows_chevron: false },
            id: id("folder"),
            focus: choose_focus,
            perform: std::rc::Rc::new(move |_, cx| {
                browser.update(cx, |browser, cx| browser.select(chosen.clone(), cx));
            }),
        });
        if let Some(focus) = open_focus {
            let (browser, opened) = (self.browser.clone(), folder.clone());
            let direction = TextDirection::translated(strings);
            let chevron = GpuiButton {
                kind: ButtonKind::Icon(direction.forward_symbol()),
                size: ButtonSize::Small,
                tone: if selected { ButtonTone::OnSelection } else { ButtonTone::Neutral },
                ..Default::default()
            }
            .element(
                Control::new(
                    id("folder-open"),
                    text!(strings, Localizable, "Open folder").into_owned(),
                    &focus,
                ),
                theme,
                ButtonAction::Press,
                move |_, cx| {
                    browser.update(cx, |browser, cx| browser.open(opened.clone(), cx));
                },
                cx,
            );
            row.controls.push(chevron.into_any_element());
        }
        row.element(theme, strings, cx)
    }

    /// The row that names a new folder, with *Create*.
    fn naming_row(
        &self,
        naming: &Naming,
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> BoxRow {
        let can_create = self.browser.read(cx).can_create_folder(naming.name.read(cx).text());
        let field = GpuiTextField { label: None, editor: naming.name.clone(), note: None }
            .element(None, direction, theme, cx);
        let picker = cx.entity().downgrade();
        let create = GpuiButton { kind: ButtonKind::FieldAction, ..Default::default() }.element(
            Control::new(
                "folder-create",
                text!(self.strings.read(cx), Localizable, "Create").into_owned(),
                &self.create,
            )
            .enabled(can_create),
            theme,
            ButtonAction::Press,
            move |_, cx| {
                // A released picker has closed.
                drop(picker.update(cx, |picker, cx| picker.create_folder(cx)));
            },
            cx,
        );
        let row = GpuiFieldRow {
            label: FieldRowLabel::Aligned,
            field,
            after: Some(create.into_any_element()),
        };
        BoxRow::Control(row.element(direction, theme, cx).into_any_element())
    }

    /// What stopped the last call: a taken name, a folder that holds other
    /// files, or a failure, under the list the person had.
    fn notices(&self, theme: GpuiTheme, cx: &App) -> Vec<AnyElement> {
        let browser = self.browser.read(cx);
        let (name_taken, not_empty, error) =
            (browser.name_taken(), browser.not_empty(), browser.error().cloned());
        let strings = self.strings.read(cx);
        let said = |id: &'static str, title: String, advice: String| {
            let heading = NoticeHeading::Titled {
                title: title.into(),
                advice: Some(advice.into()),
                listed: Vec::new(),
            };
            let look = NoticeLook::Quiet(NoticeRow::default());
            GpuiNotice::new(id, heading, StatusTone::Danger, look).element(theme, strings, cx)
        };
        let mut notices = Vec::new();
        if name_taken {
            notices.push(said(
                "folder-name-taken",
                text!(strings, Localizable, "That name is taken").into_owned(),
                text!(strings, Localizable, "Choose another name.").into_owned(),
            ));
        }
        if not_empty {
            notices.push(said(
                "folder-not-empty",
                text!(strings, Core, "ui.gpui.folder.occupied").into_owned(),
                text!(strings, Core, "ui.gpui.folder.occupied_detail").into_owned(),
            ));
        }
        if let Some(error) = error.and_then(|error| error.display_error(strings)) {
            let notice = FailureNotice {
                id: "folder-failure",
                title: None,
                error: &error,
                look: NoticeLook::Quiet(NoticeRow::default()),
                retry: None,
                details_focus: self.details_focus.clone(),
            };
            let presentations = self.presentations.clone();
            notices.push(notice.element(presentations, &self.strings, theme, cx));
        }
        notices
    }
}

impl Focusable for GpuiFolderPicker {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for GpuiFolderPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let notices = self.notices(theme, cx);
        let browser = self.browser.read(cx);
        // Before the provider's first list, only what stopped it shows.
        let Some(listing) = browser.listing() else { return div().w_full().children(notices) };
        let (path, count) = (listing.path.clone(), listing.folders.len());
        let dropbox = matches!(browser.provider(), StorageFolderProvider::Dropbox);
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let (heading, empty) = if dropbox {
            (
                text!(strings, Localizable, "Choose an empty shared folder for this library."),
                text!(strings, Localizable, "No shared folders yet"),
            )
        } else {
            (
                text!(strings, Localizable, "Choose an empty folder for this library."),
                text!(strings, Localizable, "No folders here yet"),
            )
        };
        let heading = SharedString::from(heading.into_owned());
        let heading = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("folder-heading")
            .role(Role::Label)
            .aria_value(heading.clone())
            .w_full()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shot_text(heading, cx));
        let empty = SharedString::from(empty.into_owned());

        let mut rows = Vec::new();
        if count > 0 {
            let line = window.pixel_snap(ThemeSpace::HAIRLINE);
            let list = uniform_list("folder-rows", count, cx.processor(Self::rows))
                .with_sizing_behavior(ListSizingBehavior::Infer)
                .track_scroll(&self.scroll)
                .w_full()
                .max_h((ROW_HEIGHT + line) * VISIBLE_ROWS)
                .mt(-line);
            rows.push(BoxRow::Control(div().overflow_hidden().child(list).into_any_element()));
        }
        if let Some(naming) = &self.naming {
            rows.push(self.naming_row(naming, direction, theme, cx));
        }
        let path_row = self.path_row(&path, direction, theme, cx);
        let strings = self.strings.read(cx);
        let folders = GpuiBox { rows, empty: Some(empty) }.element(theme, strings, window, cx);

        div()
            .track_focus(&self.focus)
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(heading)
            .children(path_row)
            .child(folders)
            .children(notices)
    }
}
