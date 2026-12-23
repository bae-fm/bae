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
use bae_gpui_bae_kit_views::{shot_elements::shot_text, Presentations};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_form_fields::{EditorOptions, InputKind};
use futures_util::future::Shared;
use gpui::{
    div, prelude::FluentBuilder, px, relative, App, AppContext, Context, Entity,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Task, Window,
};

use crate::{
    discogs_details_editor::GpuiDiscogsDetailsEditor,
    fact_button::{
        FactAction, FactButton, FactFace, FactPickerSetup, Press, PressingFactWrite, EMPTY_MARK,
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
pub struct ReleaseFieldsSetup {
    pub writer: ReleaseFieldWriter,
    /// Commits the fields' text for the host.
    pub commands: EditingCommitCommands,
    /// Where the menus open.
    pub stack: Entity<Presentations>,
    pub strings: Rc<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
}

struct LabelFields {
    name: Entity<GpuiInlineField>,
    catalog_number: Entity<GpuiInlineField>,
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
    labels: Vec<LabelFields>,
    barcodes: Vec<Entity<GpuiInlineField>>,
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
        let name = text!(&setup.strings, Localizable, "Year").into_owned();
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
        let shown = cx.new(|_| pressing);
        let mut fields = Self {
            setup,
            shown,
            offers,
            enabled: true,
            year,
            labels: Vec::new(),
            barcodes: Vec::new(),
        };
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

    /// Turns each field and button off, as while a save reads a file.
    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        let rows = self.labels.iter().flat_map(|row| [&row.name, &row.catalog_number]);
        for field in std::iter::once(&self.year).chain(rows).chain(&self.barcodes) {
            field.update(cx, |field, cx| field.set_enabled(enabled, window, cx));
        }
        cx.notify();
    }

    /// Gives each label and barcode its fields, and shows them their values.
    fn show_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown.read(cx);
        let labels: Vec<BridgeRawLabelEdit> =
            shown.labels.iter().map(|row| row.label.clone()).collect();
        let barcodes: Vec<String> = shown.barcodes.iter().map(|row| row.barcode.clone()).collect();
        self.labels.truncate(labels.len());
        self.barcodes.truncate(barcodes.len());
        for (index, label) in labels.into_iter().enumerate() {
            match self.labels.get(index) {
                Some(row) => {
                    row.name.update(cx, |field, cx| field.set_value(label.name, window, cx));
                    row.catalog_number
                        .update(cx, |field, cx| field.set_value(label.catalog_number, window, cx));
                }
                None => {
                    let row = self.label_fields(index, label, window, cx);
                    self.labels.push(row);
                }
            }
        }
        for (index, barcode) in barcodes.into_iter().enumerate() {
            match self.barcodes.get(index) {
                Some(field) => field.update(cx, |field, cx| field.set_value(barcode, window, cx)),
                None => {
                    let field = self.barcode_field(index, barcode, window, cx);
                    self.barcodes.push(field);
                }
            }
        }
    }

    fn label_fields(
        &self,
        index: usize,
        label: BridgeRawLabelEdit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> LabelFields {
        let strings = &self.setup.strings;
        let part = |id: &'static str,
                    name: String,
                    value: String,
                    set: fn(&mut BridgeRawLabelEdit, String),
                    window: &mut Window,
                    cx: &mut Context<Self>| {
            let (writer, shown) = (self.setup.writer.clone(), self.shown.clone());
            let id = format!("{id}-{index}").into();
            field(
                &self.setup,
                id,
                name,
                value,
                move |value, window, cx| {
                    let shown = shown.clone();
                    let change = move |cx: &mut App| {
                        let mut labels = labels(shown.read(cx));
                        match labels.get_mut(index) {
                            Some(label) => set(label, value),
                            None => warn_gone_row("label", index),
                        }
                        ReleaseFormChange::Labels(labels)
                    };
                    writer.send(change, window, cx)
                },
                window,
                cx,
            )
        };
        let name = text!(strings, Localizable, "Label").into_owned();
        let name =
            part("label-name", name, label.name, |label, value| label.name = value, window, cx);
        let catalog = text!(strings, Localizable, "Catalog number").into_owned();
        let catalog_number = part(
            "label-catalog-number",
            catalog,
            label.catalog_number,
            |label, value| label.catalog_number = value,
            window,
            cx,
        );
        LabelFields { name, catalog_number }
    }

    fn barcode_field(
        &self,
        index: usize,
        barcode: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<GpuiInlineField> {
        let (writer, shown) = (self.setup.writer.clone(), self.shown.clone());
        let name = text!(&self.setup.strings, Localizable, "Barcode").into_owned();
        field(
            &self.setup,
            format!("barcode-{index}").into(),
            name,
            barcode,
            move |value, window, cx| {
                let shown = shown.clone();
                let change = move |cx: &mut App| {
                    let mut barcodes = barcodes(shown.read(cx));
                    match barcodes.get_mut(index) {
                        Some(barcode) => *barcode = value,
                        None => warn_gone_row("barcode", index),
                    }
                    ReleaseFormChange::Barcodes(barcodes)
                };
                writer.send(change, window, cx)
            },
            window,
            cx,
        )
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

    /// A press that sends the change that `change` makes from the pressing shown when the
    /// change's turn comes, after the text of the field with the focus. A tap's click comes
    /// before the field's blur, and a change that removes a row moves the rows below it, so
    /// text sent after the change would land in the next row.
    fn sends(
        &self,
        change: impl Fn(&BridgeRawPressingEdit) -> ReleaseFormChange + Clone + 'static,
    ) -> Press {
        let (writer, shown) = (self.setup.writer.clone(), self.shown.clone());
        let commands = self.setup.commands.clone();
        Rc::new(move |window, cx| {
            let (writer, shown, change) = (writer.clone(), shown.clone(), change.clone());
            commands.commit_active_edits(cx).detach();
            // The fields take the request before the deferred change is sent.
            window.defer(cx, move |window, cx| {
                drop(writer.send(move |cx| change(shown.read(cx)), window, cx));
            });
        })
    }

    /// One row per label, name beside number, each with its remove button and the heading on
    /// the first. Add is on its own line under the last row, or beside the heading while there
    /// is none.
    fn label_rows(
        &self,
        grid: &Grid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::Div> {
        let heading = text!(&self.setup.strings, Localizable, "Label").into_owned();
        let add = self.sends(|shown| {
            let mut labels = labels(shown);
            labels.push(BridgeRawLabelEdit { name: String::new(), catalog_number: String::new() });
            ReleaseFormChange::Labels(labels)
        });
        let add = self.add_button(
            "add-label",
            text!(&self.setup.strings, Localizable, "Add label").into_owned(),
            add,
            window,
            cx,
        );
        let shown = self.shown.read(cx).labels.clone();
        let mut rows = Vec::new();
        for (index, (row, fields)) in shown.into_iter().zip(&self.labels).enumerate() {
            let remove = self.sends(move |shown| {
                let mut labels = labels(shown);
                if index < labels.len() {
                    labels.remove(index);
                } else {
                    warn_gone_row("label", index);
                }
                ReleaseFormChange::Labels(labels)
            });
            let value = grid
                .direction
                .row(div())
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .min_w_0()
                .child(fields.name.clone())
                // A long name is cut before the number is: the number keeps its width up to
                // half the row.
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .max_w(relative(0.5))
                        .child(fields.catalog_number.clone()),
                )
                .child(self.remove_button(("remove-label", index), row.removal_name, remove, cx));
            let name = if row.place.labelled { heading.clone() } else { String::new() };
            rows.push(grid.row(name, value, cx));
        }
        if rows.is_empty() {
            rows.push(grid.row(heading, add, cx));
        } else {
            rows.push(grid.row(String::new(), add, cx));
        }
        rows
    }

    /// One row per barcode, laid out as the labels' rows are.
    fn barcode_rows(
        &self,
        grid: &Grid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::Div> {
        let heading = text!(&self.setup.strings, Localizable, "Barcode").into_owned();
        let add = self.sends(|shown| {
            let mut barcodes = barcodes(shown);
            barcodes.push(String::new());
            ReleaseFormChange::Barcodes(barcodes)
        });
        let add = self.add_button(
            "add-barcode",
            text!(&self.setup.strings, Localizable, "Add barcode").into_owned(),
            add,
            window,
            cx,
        );
        let shown = self.shown.read(cx).barcodes.clone();
        let mut rows = Vec::new();
        for (index, (row, field)) in shown.into_iter().zip(&self.barcodes).enumerate() {
            let remove = self.sends(move |shown| {
                let mut barcodes = barcodes(shown);
                if index < barcodes.len() {
                    barcodes.remove(index);
                } else {
                    warn_gone_row("barcode", index);
                }
                ReleaseFormChange::Barcodes(barcodes)
            });
            let value = grid
                .direction
                .row(div())
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .min_w_0()
                .child(field.clone())
                .child(self.remove_button(("remove-barcode", index), row.barcode, remove, cx));
            let name = if row.place.labelled { heading.clone() } else { String::new() };
            rows.push(grid.row(name, value, cx));
        }
        if rows.is_empty() {
            rows.push(grid.row(heading, add, cx));
        } else {
            rows.push(grid.row(String::new(), add, cx));
        }
        rows
    }

    fn add_button(
        &self,
        id: &'static str,
        words: String,
        press: Press,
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
        remove: Press,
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
        let year =
            grid.row(text!(&strings, Localizable, "Year").into_owned(), self.year.clone(), cx);
        let media = grid.row(
            text!(&strings, Core, "core.release.media").into_owned(),
            GpuiMediaCountsEditor {
                media: pressing.facts.media,
                is_empty: pressing.media_is_empty,
                offered: self.offers.media.clone(),
                setup: facts.clone(),
            },
            cx,
        );
        let label_rows = self.label_rows(&grid, window, cx);
        let country_name = text!(&strings, Localizable, "Country").into_owned();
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
        let barcode_rows = self.barcode_rows(&grid, window, cx);
        let status_name = text!(&strings, Localizable, "Status").into_owned();
        let status = grid.row(
            status_name.clone(),
            GpuiOptionalFactPicker::status(pressing.facts.status, status_name, facts.clone()),
            cx,
        );
        let packaging_name = text!(&strings, Localizable, "Packaging").into_owned();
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
            text!(&strings, Localizable, "Details").into_owned(),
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
            .children(label_rows)
            .child(country)
            .children(barcode_rows)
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
                title: text!(&strings, Localizable, "Release").into_owned().into(),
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
    save: impl Fn(String, &mut Window, &mut App) -> Shared<Task<()>> + 'static,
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
