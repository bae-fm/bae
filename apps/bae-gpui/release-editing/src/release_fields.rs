//! The editable release facts under a ruled Release header.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    diagnostics::warn_gone_row,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeCandidateEditField, BridgePressingFactEdit, BridgePressingOffers, BridgeRawLabelEdit,
    BridgeRawPressingEdit,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_bae_kit_views::{shot_elements::shot_text, Presentations, WindowAction};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_form_fields::{EditorOptions, InputKind};
use bae_gpui_services::commit_fields::Stored;
use futures_util::future::Shared;
use gpui::{
    div, prelude::FluentBuilder, px, relative, AnyElement, App, AppContext, Context, Entity,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Task, Window,
};

use crate::{
    discogs_details_editor::GpuiDiscogsDetailsEditor,
    fact_button::{
        FactAction, FactButton, FactFace, FactPickerSetup, PressingFactWrite, EMPTY_MARK,
    },
    media_counts_editor::GpuiMediaCountsEditor,
    optional_fact_picker::GpuiOptionalFactPicker,
    release_area_picker::GpuiReleaseAreaPicker,
    remove_entry_button::GpuiRemoveEntryButton,
    GpuiFormHeading, GpuiInlineField, InlineFieldOptions, ReleaseFieldWriter,
};

const LABEL_WIDTH: Pixels = px(64.);
/// The least height of a row: the inline fields are 22 points tall.
const ROW_HEIGHT: Pixels = px(24.);

/// What the release's fields are built from, apart from the values they show.
#[derive(Clone)]
pub struct ReleaseFieldsSetup {
    pub writer: ReleaseFieldWriter,
    /// Commits the fields' text for the host.
    pub commands: EditingCommitCommands,
    /// Where the menus open.
    pub stack: Entity<Presentations>,
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
}

#[derive(Clone)]
struct LabelFields {
    name: Entity<GpuiInlineField>,
    catalog_number: Entity<GpuiInlineField>,
}

/// One list of the pressing, which a change to it sends whole.
struct PressingList<Entry> {
    /// What a log calls the list.
    name: &'static str,
    entries: fn(&BridgeRawPressingEdit) -> Vec<Entry>,
    change: fn(Vec<Entry>) -> ReleaseFormChange,
    blank: fn() -> Entry,
    add_id: &'static str,
    remove_id: &'static str,
}

// A list is functions and ids, so it copies whatever its entries are.
impl<Entry> Clone for PressingList<Entry> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Entry> Copy for PressingList<Entry> {}

const LABELS: PressingList<BridgeRawLabelEdit> = PressingList {
    name: "labels",
    entries: labels,
    change: ReleaseFormChange::Labels,
    blank: || BridgeRawLabelEdit { name: String::new(), catalog_number: String::new() },
    add_id: "add-label",
    remove_id: "remove-label",
};

const BARCODES: PressingList<String> = PressingList {
    name: "barcodes",
    entries: barcodes,
    change: ReleaseFormChange::Barcodes,
    blank: String::new,
    add_id: "add-barcode",
    remove_id: "remove-barcode",
};

/// The fields of each entry of one list of the pressing, in the list's order. A removal takes
/// out its own entry's fields, so the field a person is typing in stays with its entry.
struct ListRows<Fields> {
    rows: Vec<ListRow<Fields>>,
    /// The key of the next row made. A row keeps its key for as long as the list has its entry.
    next_key: usize,
    /// The row whose removal is on its way to the form.
    leaving: Option<usize>,
}

struct ListRow<Fields> {
    key: usize,
    fields: Fields,
}

impl<Fields> ListRows<Fields> {
    fn empty() -> Self {
        Self { rows: Vec::new(), next_key: 0, leaving: None }
    }

    fn position(&self, key: usize) -> Option<usize> {
        self.rows.iter().position(|row| row.key == key)
    }

    /// Drops the rows that a list of `count` entries no longer has, the removed entry's or
    /// else the last ones, and returns them.
    fn keep(&mut self, count: usize) -> Vec<ListRow<Fields>> {
        let mut dropped = Vec::new();
        if count + 1 == self.rows.len() {
            if let Some(position) = self.leaving.take().and_then(|key| self.position(key)) {
                dropped.push(self.rows.remove(position));
            }
        }
        dropped.extend(self.rows.drain(count.min(self.rows.len())..));
        dropped
    }
}

/// The text fields of one entry's row.
trait EntryFields {
    fn all(&self) -> impl Iterator<Item = &Entity<GpuiInlineField>>;
}

impl EntryFields for LabelFields {
    fn all(&self) -> impl Iterator<Item = &Entity<GpuiInlineField>> {
        [&self.name, &self.catalog_number].into_iter()
    }
}

impl EntryFields for Entity<GpuiInlineField> {
    fn all(&self) -> impl Iterator<Item = &Entity<GpuiInlineField>> {
        std::iter::once(self)
    }
}

/// One entry's line: its row's key, what its Remove button calls it and its fields.
struct EntryLine {
    key: usize,
    removal_name: String,
    fields: Vec<AnyElement>,
}

/// The year, media, labels, barcodes, country, status, packaging and Discogs details of one
/// pressing, each of which a person edits where it stands.
pub struct GpuiReleaseFields {
    setup: ReleaseFieldsSetup,
    /// The pressing the fields show. A change to a list is made from it when its turn to be
    /// sent comes, so it builds on the form that the change before it returned.
    shown: Entity<BridgeRawPressingEdit>,
    offers: BridgePressingOffers,
    enabled: bool,
    year: Entity<GpuiInlineField>,
    labels: Entity<ListRows<LabelFields>>,
    barcodes: Entity<ListRows<Entity<GpuiInlineField>>>,
}

impl GpuiReleaseFields {
    pub fn new(
        setup: ReleaseFieldsSetup,
        pressing: BridgeRawPressingEdit,
        offers: BridgePressingOffers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let writer = setup.writer.clone();
        let name = text!(setup.strings.read(cx), Localizable, "Year").into_owned();
        let year = field(
            &setup,
            "release-year".into(),
            name,
            pressing.year.clone(),
            move |value, window, cx| {
                let change = move |_: &mut App| ReleaseFormChange::Field {
                    field: BridgeCandidateEditField::PressingYear,
                    value,
                };
                writer.send(change, window, cx)
            },
            window,
            cx,
        );
        cx.observe(&setup.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&setup.strings, |fields, _, cx| fields.rename(cx)).detach();
        let shown = cx.new(|_| pressing);
        let labels = cx.new(|_| ListRows::empty());
        let barcodes = cx.new(|_| ListRows::empty());
        let mut fields = Self { setup, shown, offers, enabled: true, year, labels, barcodes };
        fields.show_rows(window, cx);
        fields
    }

    /// Takes the pressing and offers of the form.
    pub fn set_values(
        &mut self,
        pressing: BridgeRawPressingEdit,
        offers: BridgePressingOffers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.year.update(cx, |field, cx| field.set_value(pressing.year.clone(), window, cx));
        self.shown.update(cx, |shown, _| *shown = pressing);
        self.offers = offers;
        self.show_rows(window, cx);
        cx.notify();
    }

    /// Names each field in the window's new language.
    fn rename(&mut self, cx: &mut Context<Self>) {
        let strings = self.setup.strings.read(cx);
        let year = text!(strings, Localizable, "Year").into_owned();
        let label = text!(strings, Localizable, "Label").into_owned();
        let catalog = text!(strings, Localizable, "Catalog number").into_owned();
        let barcode = text!(strings, Localizable, "Barcode").into_owned();
        let labels = self.labels.read(cx).rows.iter();
        let named: Vec<_> = std::iter::once((self.year.clone(), year))
            .chain(labels.flat_map(|row| {
                [
                    (row.fields.name.clone(), label.clone()),
                    (row.fields.catalog_number.clone(), catalog.clone()),
                ]
            }))
            .chain(
                self.barcodes.read(cx).rows.iter().map(|row| (row.fields.clone(), barcode.clone())),
            )
            .collect();
        for (field, name) in named {
            field.update(cx, |field, cx| field.set_words(name, EMPTY_MARK.into(), cx));
        }
        cx.notify();
    }

    /// Turns each field and button off, as while a save reads a file.
    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        let labels = self.labels.read(cx).rows.iter();
        let barcodes = self.barcodes.read(cx).rows.iter();
        let fields: Vec<_> = std::iter::once(&self.year)
            .chain(labels.flat_map(|row| row.fields.all()))
            .chain(barcodes.flat_map(|row| row.fields.all()))
            .cloned()
            .collect();
        for field in fields {
            field.update(cx, |field, cx| field.set_enabled(enabled, window, cx));
        }
        cx.notify();
    }

    /// Gives each label and barcode its fields, and shows them their values.
    fn show_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pressing = self.shown.read(cx);
        let (labels, barcodes) = (labels(pressing), barcodes(pressing));
        let show_label = |row: &LabelFields,
                          label: BridgeRawLabelEdit,
                          window: &mut Window,
                          cx: &mut Context<Self>| {
            row.name.update(cx, |field, cx| field.set_value(label.name, window, cx));
            row.catalog_number
                .update(cx, |field, cx| field.set_value(label.catalog_number, window, cx));
        };
        let rows = self.labels.clone();
        self.show_list((&rows, LABELS.name), labels, show_label, Self::label_fields, window, cx);
        let show_barcode = |field: &Entity<GpuiInlineField>,
                            barcode: String,
                            window: &mut Window,
                            cx: &mut Context<Self>| {
            field.update(cx, |field, cx| field.set_value(barcode, window, cx));
        };
        let rows = self.barcodes.clone();
        self.show_list(
            (&rows, BARCODES.name),
            barcodes,
            show_barcode,
            Self::barcode_field,
            window,
            cx,
        );
    }

    /// Shows one list's `entries` in its rows, and makes the fields of each entry past them.
    fn show_list<Entry, Fields: EntryFields + Clone + 'static>(
        &self,
        (rows, list): (&Entity<ListRows<Fields>>, &'static str),
        entries: Vec<Entry>,
        show: impl Fn(&Fields, Entry, &mut Window, &mut Context<Self>),
        make: fn(&Self, usize, Entry, &mut Window, &mut Context<Self>) -> Fields,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for row in rows.update(cx, |rows, _| rows.keep(entries.len())) {
            // A field that leaves with its row takes the text it has not sent with it.
            let mut fields = row.fields.all();
            if fields.any(|field| field.read(cx).field().read(cx).has_unsent_text(cx)) {
                warn_gone_row(list, row.key);
            }
        }
        for (position, entry) in entries.into_iter().enumerate() {
            match rows.read(cx).rows.get(position).map(|row| row.fields.clone()) {
                Some(fields) => show(&fields, entry, window, cx),
                None => {
                    let key = rows.read(cx).next_key;
                    let fields = make(self, key, entry, window, cx);
                    rows.update(cx, |rows, _| {
                        rows.next_key += 1;
                        rows.rows.push(ListRow { key, fields });
                    });
                }
            }
        }
    }

    fn label_fields(
        &self,
        key: usize,
        label: BridgeRawLabelEdit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> LabelFields {
        let strings = self.setup.strings.read(cx);
        let name = text!(strings, Localizable, "Label").into_owned();
        let catalog = text!(strings, Localizable, "Catalog number").into_owned();
        let name = self.entry_field(
            LABELS,
            (&self.labels, key),
            ("label-name", name, label.name),
            |label, value| label.name = value,
            window,
            cx,
        );
        let catalog_number = self.entry_field(
            LABELS,
            (&self.labels, key),
            ("label-catalog-number", catalog, label.catalog_number),
            |label, value| label.catalog_number = value,
            window,
            cx,
        );
        LabelFields { name, catalog_number }
    }

    fn barcode_field(
        &self,
        key: usize,
        barcode: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<GpuiInlineField> {
        let name = text!(self.setup.strings.read(cx), Localizable, "Barcode").into_owned();
        self.entry_field(
            BARCODES,
            (&self.barcodes, key),
            ("barcode", name, barcode),
            |barcode, value| *barcode = value,
            window,
            cx,
        )
    }

    /// The field of one part of the entry whose row is `key`, which `set` writes into that
    /// entry, with its id, the name a screen reader calls it and its value. The field is off
    /// while the others are.
    fn entry_field<Entry: 'static, Fields: 'static>(
        &self,
        list: PressingList<Entry>,
        (rows, key): (&Entity<ListRows<Fields>>, usize),
        (id, name, value): (&'static str, String, String),
        set: fn(&mut Entry, String),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<GpuiInlineField> {
        let (writer, shown, rows) = (self.setup.writer.clone(), self.shown.clone(), rows.clone());
        let save = move |value, window: &mut Window, cx: &mut App| {
            let (shown, rows) = (shown.clone(), rows.clone());
            let change = move |cx: &mut App| {
                let mut entries = (list.entries)(shown.read(cx));
                // The entry can go before this text's turn comes: a person removes it and goes
                // on typing in its field, or the form loses it.
                match rows.read(cx).position(key) {
                    Some(position) => set(&mut entries[position], value),
                    None => warn_gone_row(list.name, key),
                }
                (list.change)(entries)
            };
            writer.send(change, window, cx)
        };
        let id = format!("{id}-{key}").into();
        let field = field(&self.setup, id, name, value, save, window, cx);
        field.update(cx, |field, cx| field.set_enabled(self.enabled, window, cx));
        field
    }

    fn fact_setup(&self, cx: &App) -> FactPickerSetup {
        let writer = self.setup.writer.clone();
        let write: PressingFactWrite = Rc::new(move |edit: BridgePressingFactEdit, window, cx| {
            drop(writer.send(move |_| ReleaseFormChange::PressingFact(edit), window, cx));
        });
        FactPickerSetup {
            write,
            enabled: self.enabled,
            stack: self.setup.stack.clone(),
            strings: self.setup.strings.clone(),
            theme: self.theme(cx),
        }
    }

    fn theme(&self, cx: &App) -> GpuiTheme {
        self.setup.theme.read(cx).theme()
    }

    /// A press that sends the change that `change` makes when its turn comes, after the text
    /// of the field with the focus. A tap's click comes before the field's blur, and a change
    /// that removes a row takes its fields, so text sent after the change would be lost.
    /// `answered` runs once the form has answered the change.
    fn sends(
        &self,
        change: impl Fn(&mut App) -> ReleaseFormChange + Clone + 'static,
        answered: impl Fn(&mut App) + Clone + 'static,
    ) -> WindowAction {
        let writer = self.setup.writer.clone();
        let commands = self.setup.commands.clone();
        Rc::new(move |window, cx| {
            let (writer, change, answered) = (writer.clone(), change.clone(), answered.clone());
            commands.commit_active_edits(cx).detach();
            // The fields take the request before the deferred change is sent.
            window.defer(cx, move |window, cx| {
                drop(writer.send_then(change, answered, window, cx));
            });
        })
    }

    /// The value of one list's row of the grid: a line for each entry with its fields and its
    /// Remove button, then Add, which says `add_words`.
    fn list_lines<Entry: 'static, Fields: 'static>(
        &self,
        list: PressingList<Entry>,
        rows: &Entity<ListRows<Fields>>,
        (entries, add_words): (Vec<EntryLine>, String),
        direction: TextDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let shown = self.shown.clone();
        let add = self.sends(
            move |cx| {
                let mut entries = (list.entries)(shown.read(cx));
                entries.push((list.blank)());
                (list.change)(entries)
            },
            |_| {},
        );
        let add = self.add_button(list.add_id, add_words, add, window, cx);
        let mut lines = Vec::new();
        for (position, EntryLine { key, removal_name, fields }) in entries.into_iter().enumerate() {
            let (shown, rows) = (self.shown.clone(), rows.clone());
            let answered = rows.clone();
            let remove = self.sends(
                move |cx| {
                    let mut entries = (list.entries)(shown.read(cx));
                    // A second press on one Remove finds its entry already gone.
                    match rows.read(cx).position(key) {
                        Some(position) => {
                            entries.remove(position);
                            rows.update(cx, |rows, _| rows.leaving = Some(key));
                        }
                        None => warn_gone_row(list.name, key),
                    }
                    (list.change)(entries)
                },
                // The form has taken the removal by now, or it never will.
                move |cx| answered.update(cx, |rows, _| rows.leaving = None),
            );
            // The button's id is its place in the list, so the keyboard focus stays there when
            // the entry below moves up.
            let id = (list.remove_id, position);
            let remove = self.remove_button(id, removal_name, remove, cx);
            let line = direction.row(div()).items_center().gap(ThemeSpace::COMPACT).min_w_0();
            lines.push(line.children(fields).child(remove).into_any_element());
        }
        lines.push(add);
        div().flex_1().min_w_0().flex().flex_col().gap(ThemeSpace::COMPACT).children(
            lines.into_iter().map(|line| div().min_h(ROW_HEIGHT).flex().items_center().child(line)),
        )
    }

    fn add_button(
        &self,
        id: &'static str,
        words: String,
        press: WindowAction,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        FactButton {
            id: id.into(),
            label: words.clone(),
            face: FactFace::Add(words.into()),
            action: FactAction::Press(press),
        }
        .element(self.enabled, self.theme(cx), window, cx)
        .into_any_element()
    }

    fn remove_button(
        &self,
        id: (&'static str, usize),
        what: String,
        remove: WindowAction,
        cx: &App,
    ) -> GpuiRemoveEntryButton {
        GpuiRemoveEntryButton {
            id: id.into(),
            what,
            enabled: self.enabled,
            remove,
            strings: self.setup.strings.clone(),
            theme: self.theme(cx),
        }
    }
}

impl Render for GpuiReleaseFields {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let strings = self.setup.strings.clone();
        let theme = self.theme(cx);
        let grid = Grid { direction: self.setup.stack.read(cx).direction(cx), theme };
        let facts = self.fact_setup(cx);
        let pressing = self.shown.read(cx).clone();
        let year = grid.row(
            text!(strings.read(cx), Localizable, "Year").into_owned(),
            self.year.clone(),
            cx,
        );
        let media = grid.row(
            text!(strings.read(cx), Core, "core.release.media").into_owned(),
            GpuiMediaCountsEditor {
                media: pressing.facts.media,
                is_empty: pressing.media_is_empty,
                offered: self.offers.media.clone(),
                setup: facts.clone(),
            },
            cx,
        );
        let label_lines: Vec<EntryLine> = self
            .labels
            .read(cx)
            .rows
            .iter()
            .zip(&pressing.labels)
            .map(|(row, entry)| {
                let name = row.fields.name.clone().into_any_element();
                // A long name is cut before the number is: the number keeps its width up to
                // half the row.
                let catalog_number = div()
                    .flex()
                    .flex_none()
                    .max_w(relative(0.5))
                    .child(row.fields.catalog_number.clone())
                    .into_any_element();
                EntryLine {
                    key: row.key,
                    removal_name: entry.removal_name.clone(),
                    fields: vec![name, catalog_number],
                }
            })
            .collect();
        let add_label = text!(strings.read(cx), Localizable, "Add label").into_owned();
        let label_lines = self.list_lines(
            LABELS,
            &self.labels.clone(),
            (label_lines, add_label),
            grid.direction,
            window,
            cx,
        );
        let label_name = text!(strings.read(cx), Localizable, "Label").into_owned();
        let labels = grid.row(label_name, label_lines, cx);
        let country_name = text!(strings.read(cx), Localizable, "Country").into_owned();
        let country = grid.row(
            country_name.clone(),
            GpuiReleaseAreaPicker {
                id: "country".into(),
                name: country_name,
                area: pressing.facts.area,
                setup: facts.clone(),
            },
            cx,
        );
        let barcode_lines: Vec<EntryLine> = self
            .barcodes
            .read(cx)
            .rows
            .iter()
            .zip(&pressing.barcodes)
            .map(|(row, entry)| EntryLine {
                key: row.key,
                removal_name: entry.barcode.clone(),
                fields: vec![row.fields.clone().into_any_element()],
            })
            .collect();
        let add_barcode = text!(strings.read(cx), Localizable, "Add barcode").into_owned();
        let barcode_lines = self.list_lines(
            BARCODES,
            &self.barcodes.clone(),
            (barcode_lines, add_barcode),
            grid.direction,
            window,
            cx,
        );
        let barcode_name = text!(strings.read(cx), Localizable, "Barcode").into_owned();
        let barcodes = grid.row(barcode_name, barcode_lines, cx);
        let status_name = text!(strings.read(cx), Localizable, "Status").into_owned();
        let status = grid.row(
            status_name.clone(),
            GpuiOptionalFactPicker::status(pressing.facts.status, status_name, facts.clone()),
            cx,
        );
        let packaging_name = text!(strings.read(cx), Localizable, "Packaging").into_owned();
        let packaging = grid.row(
            packaging_name.clone(),
            GpuiOptionalFactPicker::packaging(
                pressing.facts.packaging,
                packaging_name,
                facts.clone(),
            ),
            cx,
        );
        let details = grid.row(
            text!(strings.read(cx), Localizable, "Details").into_owned(),
            GpuiDiscogsDetailsEditor {
                details: pressing.facts.discogs_details,
                is_empty: pressing.discogs_details_are_empty,
                offered: self.offers.discogs_details.clone(),
                setup: facts,
            },
            cx,
        );
        let rows = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .child(year)
            .child(media)
            .child(labels)
            .child(country)
            .child(barcodes)
            .child(status)
            .child(packaging)
            .child(details);
        div()
            .id("release-fields")
            .role(Role::Group)
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .child(GpuiFormHeading {
                title: text!(strings.read(cx), Localizable, "Release").into_owned().into(),
                theme,
            })
            .child(rows)
    }
}

/// The two columns of the fields: each row's name, set against its value.
struct Grid {
    direction: TextDirection,
    theme: GpuiTheme,
}

impl Grid {
    fn row(&self, name: String, value: impl IntoElement, cx: &App) -> gpui::Div {
        let rtl = self.direction.is_rtl();
        let name = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .w(LABEL_WIDTH)
            .h(ROW_HEIGHT)
            .flex_none()
            .flex()
            .items_center()
            .when(!rtl, |view| view.justify_end())
            .when(rtl, |view| view.justify_start())
            .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .when(!name.is_empty(), |view| {
                view.child(div().min_w_0().truncate().child(shot_text(name, cx)))
            });
        self.direction
            .row(div())
            .items_start()
            .gap(ThemeSpace::GROUP)
            .child(name)
            .child(div().flex_1().min_w_0().min_h(ROW_HEIGHT).flex().items_center().child(value))
    }
}

fn labels(pressing: &BridgeRawPressingEdit) -> Vec<BridgeRawLabelEdit> {
    pressing.labels.iter().map(|row| row.label.clone()).collect()
}

fn barcodes(pressing: &BridgeRawPressingEdit) -> Vec<String> {
    pressing.barcodes.iter().map(|row| row.barcode.clone()).collect()
}

/// A field as wide as its value, or as wide as an empty field is, showing the form's dash.
fn field(
    setup: &ReleaseFieldsSetup,
    id: SharedString,
    name: String,
    value: String,
    save: impl Fn(String, &mut Window, &mut App) -> Shared<Task<Stored>> + 'static,
    window: &mut Window,
    cx: &mut Context<GpuiReleaseFields>,
) -> Entity<GpuiInlineField> {
    let options = InlineFieldOptions {
        editor: EditorOptions {
            id,
            label: name.into(),
            placeholder: EMPTY_MARK.into(),
            input: InputKind::Text,
        },
        large: false,
        quiet: false,
        fits_value: true,
        empty_mark: true,
    };
    cx.new(|cx| {
        let theme = setup.theme.clone();
        GpuiInlineField::new(options, value, theme, &setup.commands, save, window, cx)
    })
}
