//! The Import pane: where bae looks albums up, the Discogs key, and what bae imports without
//! asking. A build with mirrors lists each catalog's sources, and a build without them has one
//! switch for each catalog. Each control writes through core and shows its choice until the write
//! returns.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::SourceNamed,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCatalogService, BridgeConfig, BridgeDiscogsTokenStatus, BridgeImportDestination,
    BridgeLookupCatalog, BridgeSourceAvailability, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AlertButtonRole, AlertRequest, GpuiRow,
    GpuiSection, PopUpChoose,
};
use bae_gpui_components::{
    link_under_pointer, BoxRow, GpuiBox, GpuiNote, GpuiQueueInsertLine, HoverLink, LinkBox,
    OpenWebPage,
};
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_services::{
    desktop_services::DesktopServices, importer::Importer, ui_store::web_page_opener,
    web_links::OpenPage,
};
use gpui::{
    div, prelude::FluentBuilder, App, AppContext, Context, DragMoveEvent, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Render, SharedString, Styled, Subscription,
    Window,
};

use crate::{
    discogs_key::DiscogsKey,
    gpui_grip_row::{GpuiGripRow, RowMove},
    linked_paragraph::LinkedParagraph,
    pane_column::pane_column,
    setting_toggle_row::SettingToggleRow,
    setting_write::{held_or, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
};

/// What the Import pane calls, and what opens the pages its links name.
pub struct ImportPaneCalls<H: DesktopServices> {
    importer: Arc<H::Importer>,
    /// Reads, saves and checks the Discogs key.
    settings: Arc<H::Settings>,
    open_page: OpenPage,
}

impl<H: DesktopServices> ImportPaneCalls<H> {
    pub fn new(
        importer: Arc<H::Importer>,
        settings: Arc<H::Settings>,
        open_page: OpenPage,
    ) -> Self {
        Self { importer, settings, open_page }
    }
}

impl<H: DesktopServices> Clone for ImportPaneCalls<H> {
    fn clone(&self) -> Self {
        Self {
            importer: self.importer.clone(),
            settings: self.settings.clone(),
            open_page: self.open_page.clone(),
        }
    }
}

/// Each source a switch turns, at its place in the pane's arrays.
const SOURCES: [(BridgeLookupCatalog, BridgeCatalogService); 4] = [
    (BridgeLookupCatalog::MusicBrainz, BridgeCatalogService::Mirror),
    (BridgeLookupCatalog::MusicBrainz, BridgeCatalogService::Official),
    (BridgeLookupCatalog::Discogs, BridgeCatalogService::Mirror),
    (BridgeLookupCatalog::Discogs, BridgeCatalogService::Official),
];

/// The place of a catalog in the pane's arrays of catalogs.
fn catalog_place(catalog: BridgeLookupCatalog) -> usize {
    match catalog {
        BridgeLookupCatalog::MusicBrainz => 0,
        BridgeLookupCatalog::Discogs => 1,
    }
}

/// The place of a source in [`SOURCES`].
fn source_place(catalog: BridgeLookupCatalog, service: BridgeCatalogService) -> usize {
    let service = match service {
        BridgeCatalogService::Mirror => 0,
        BridgeCatalogService::Official => 1,
    };
    catalog_place(catalog) * 2 + service
}

/// Whether the switch of `catalog`'s `service` is on, key or no key.
pub(crate) fn is_on(
    config: &BridgeConfig,
    catalog: BridgeLookupCatalog,
    service: BridgeCatalogService,
) -> bool {
    config.lookup_catalogs.iter().any(|setting| {
        setting.catalog == catalog
            && setting.service == service
            && setting.availability != BridgeSourceAvailability::Off
    })
}

/// Whether this build asks mirrors of the catalogs, which core lists among the sources.
fn has_mirrors(config: &BridgeConfig) -> bool {
    config.lookup_catalogs.iter().any(|setting| setting.service == BridgeCatalogService::Mirror)
}

/// The source of `catalog` that the config says bae asks first.
fn stored_first(config: &BridgeConfig, catalog: BridgeLookupCatalog) -> BridgeCatalogService {
    config
        .lookup_catalogs
        .iter()
        .find(|setting| setting.catalog == catalog)
        .expect("a listed catalog has a source")
        .service
}

/// A setting that a switch turns.
#[derive(Clone, Copy)]
enum Setting {
    Identify,
    Source(BridgeLookupCatalog, BridgeCatalogService),
    ImportWhenIdentified,
}

impl Setting {
    fn stored(self, config: &BridgeConfig) -> bool {
        match self {
            Self::Identify => config.identify_automatically,
            Self::Source(catalog, service) => is_on(config, catalog, service),
            Self::ImportWhenIdentified => config.import_when_identified,
        }
    }
}

/// The choices whose writes have not returned.
#[derive(Default)]
struct Holds {
    identify: Option<HeldWhileWriting<bool>>,
    /// Each source's switch, at its place in [`SOURCES`].
    sources: [Option<HeldWhileWriting<bool>>; 4],
    /// The source of each catalog that the person moved first, at the catalog's place.
    first: [Option<HeldWhileWriting<BridgeCatalogService>>; 2],
    import_when_identified: Option<HeldWhileWriting<bool>>,
    destination: Option<HeldWhileWriting<BridgeImportDestination>>,
}

impl Holds {
    fn switch(&self, setting: Setting) -> &Option<HeldWhileWriting<bool>> {
        match setting {
            Setting::Identify => &self.identify,
            Setting::Source(catalog, service) => &self.sources[source_place(catalog, service)],
            Setting::ImportWhenIdentified => &self.import_when_identified,
        }
    }
}

/// The focus of each control of the pane.
struct Focuses {
    identify: FocusHandle,
    /// Each source's switch, at its place in [`SOURCES`].
    sources: [FocusHandle; 4],
    /// Each source's grip, at its place in [`SOURCES`].
    grips: [FocusHandle; 4],
    import_when_identified: FocusHandle,
    destination: FocusHandle,
}

/// What a drag of a source's row carries.
#[derive(Clone, Copy)]
struct SourceDrag {
    catalog: BridgeLookupCatalog,
    service: BridgeCatalogService,
}

pub struct GpuiSettingsImport<H: DesktopServices> {
    parts: SettingsPaneParts,
    config_store: ConfigStore,
    calls: ImportPaneCalls<H>,
    key: Entity<DiscogsKey<H::Settings>>,
    holds: Holds,
    focuses: Focuses,
    /// The source whose row a drag of the catalog's other source is over.
    target: Option<(BridgeLookupCatalog, BridgeCatalogService)>,
    /// The catalog's paragraph and the box of a link in it that the pointer is over.
    hovered: Option<(usize, LinkBox)>,
    _subscriptions: [Subscription; 5],
}

impl<H: DesktopServices> GpuiSettingsImport<H> {
    /// The pane, which reads what it shows until it is dropped.
    pub fn new(
        parts: SettingsPaneParts,
        config_store: ConfigStore,
        calls: ImportPaneCalls<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = cx.new(|cx| DiscogsKey::new(parts.clone(), calls.settings.clone(), window, cx));
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&parts.config, |_, _, cx| cx.notify()),
            cx.observe(config_store.recorded(), |_, _, cx| cx.notify()),
            cx.observe(&key, |_, _, cx| cx.notify()),
        ];
        Self {
            parts,
            config_store,
            calls,
            key,
            holds: Holds::default(),
            focuses: Focuses {
                identify: cx.focus_handle(),
                sources: std::array::from_fn(|_| cx.focus_handle()),
                grips: std::array::from_fn(|_| cx.focus_handle()),
                import_when_identified: cx.focus_handle(),
                destination: cx.focus_handle(),
            },
            target: None,
            hovered: None,
            _subscriptions: subscriptions,
        }
    }

    /// Whether the switch of `setting` is on, as the person last chose while a write runs.
    fn shown(&self, setting: Setting, cx: &App) -> bool {
        held_or(self.holds.switch(setting), setting.stored(self.parts.config.read(cx)))
    }

    /// The sources of `catalog` in the order drawn: core's, or the person's while its write runs.
    fn shown_sources(&self, catalog: BridgeLookupCatalog, cx: &App) -> Vec<BridgeCatalogService> {
        let config = self.parts.config.read(cx);
        let mut sources: Vec<_> = config
            .lookup_catalogs
            .iter()
            .filter(|setting| setting.catalog == catalog)
            .map(|setting| setting.service)
            .collect();
        if let Some(held) = &self.holds.first[catalog_place(catalog)] {
            sources.sort_by_key(|service| service != held.value());
        }
        sources
    }

    /// Turns a switch. Turning discogs.com off with a key saved asks first, since that clears the
    /// key.
    fn turn(&mut self, setting: Setting, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let discogs = matches!(
            setting,
            Setting::Source(BridgeLookupCatalog::Discogs, BridgeCatalogService::Official)
        );
        let saved = self.parts.config.read(cx).discogs_token_status
            != BridgeDiscogsTokenStatus::NotConfigured;
        if discogs && !on && saved {
            self.ask_to_turn_off_discogs(window, cx);
        } else {
            self.choose(setting, on, cx);
        }
    }

    fn ask_to_turn_off_discogs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The question stays when the window shows another pane, so its answer needs no pane.
        let pane = cx.weak_entity();
        let (importer, parts) = (self.calls.importer.clone(), self.parts.clone());
        let turn_off = Rc::new(move |_: &mut Window, cx: &mut App| {
            let (discogs, official) =
                (BridgeLookupCatalog::Discogs, BridgeCatalogService::Official);
            let chosen = pane
                .update(cx, |pane, cx| pane.choose(Setting::Source(discogs, official), false, cx));
            if chosen.is_err() {
                let write = importer.clone().set_metadata_source_enabled(discogs, official, false);
                parts.send("Save a catalog's switch", write, cx);
            }
        });
        let mirrors = has_mirrors(self.parts.config.read(cx));
        let strings = self.parts.strings.read(cx);
        // With a mirror of Discogs, which bae goes on asking, the question names discogs.com.
        let title = if mirrors {
            text!(strings, Localizable, "Turn off discogs.com?")
        } else {
            text!(strings, Localizable, "Turn off Discogs?")
        };
        let request = AlertRequest::confirmation(
            title.into_owned().into(),
            Some(
                text!(strings, Localizable, "bae will delete your saved key.").into_owned().into(),
            ),
            text!(strings, Localizable, "Turn off").into_owned().into(),
            AlertButtonRole::Action,
            strings,
            turn_off,
        );
        self.parts.presentations.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }

    /// Writes a switch's value.
    fn choose(&mut self, setting: Setting, on: bool, cx: &mut Context<Self>) {
        let importer = self.calls.importer.clone();
        let parts = self.parts.clone();
        match setting {
            Setting::Identify => {
                let switch = SettingWrite {
                    held: |pane: &mut Self| &mut pane.holds.identify,
                    stored: |pane: &Self, cx| Setting::Identify.stored(pane.parts.config.read(cx)),
                };
                let write = importer.set_identify_automatically(on);
                switch.save(self, on, "Save Identify automatically", write, &parts, cx);
            }
            Setting::Source(catalog, service) => {
                let switch = match source_place(catalog, service) {
                    0 => Self::source_switch::<0>(),
                    1 => Self::source_switch::<1>(),
                    2 => Self::source_switch::<2>(),
                    _ => Self::source_switch::<3>(),
                };
                let write = importer.set_metadata_source_enabled(catalog, service, on);
                switch.save(self, on, "Save a catalog's switch", write, &parts, cx);
            }
            Setting::ImportWhenIdentified => {
                let switch = SettingWrite {
                    held: |pane: &mut Self| &mut pane.holds.import_when_identified,
                    stored: |pane: &Self, cx| {
                        Setting::ImportWhenIdentified.stored(pane.parts.config.read(cx))
                    },
                };
                let write = importer.set_import_when_identified(on);
                let operation = "Save Import automatically when identified";
                switch.save(self, on, operation, write, &parts, cx);
            }
        }
    }

    /// The setting that the switch of the source at `PLACE` in [`SOURCES`] writes.
    fn source_switch<const PLACE: usize>() -> SettingWrite<Self, bool> {
        SettingWrite {
            held: |pane: &mut Self| &mut pane.holds.sources[PLACE],
            stored: |pane: &Self, cx| {
                let (catalog, service) = SOURCES[PLACE];
                is_on(pane.parts.config.read(cx), catalog, service)
            },
        }
    }

    /// Moves the source as the person asks from its grip.
    fn move_source(
        &mut self,
        catalog: BridgeLookupCatalog,
        service: BridgeCatalogService,
        step: RowMove,
        cx: &mut Context<Self>,
    ) {
        let shown = self.shown_sources(catalog, cx);
        let stays = match step {
            RowMove::Up => shown.first() == Some(&service),
            RowMove::Down => shown.last() == Some(&service),
            RowMove::Press => false,
        };
        if !stays {
            self.swap(catalog, cx);
        }
    }

    /// Puts the second source of `catalog` first.
    fn swap(&mut self, catalog: BridgeLookupCatalog, cx: &mut Context<Self>) {
        let second = *self.shown_sources(catalog, cx).last().expect("a listed catalog has sources");
        let order = match catalog_place(catalog) {
            0 => Self::source_order::<0>(),
            _ => Self::source_order::<1>(),
        };
        let write = self.calls.importer.clone().set_metadata_source_first(catalog, second);
        let parts = self.parts.clone();
        order.save(self, second, "Save a catalog's order", write, &parts, cx);
    }

    /// The order of the sources of the catalog at `PLACE`.
    fn source_order<const PLACE: usize>() -> SettingWrite<Self, BridgeCatalogService> {
        SettingWrite {
            held: |pane: &mut Self| &mut pane.holds.first[PLACE],
            stored: |pane: &Self, cx| {
                let (catalog, _) = SOURCES[PLACE * 2];
                stored_first(pane.parts.config.read(cx), catalog)
            },
        }
    }

    /// Takes whether a drag of the catalog's other source is over the row of `row`.
    fn drag_over(
        &mut self,
        row: (BridgeLookupCatalog, BridgeCatalogService),
        over: bool,
        cx: &mut Context<Self>,
    ) {
        let target = match (over, self.target == Some(row)) {
            (true, _) => Some(row),
            (false, true) => None,
            (false, false) => self.target,
        };
        if target != self.target {
            self.target = target;
            cx.notify();
        }
    }

    fn choose_destination(&mut self, destination: BridgeImportDestination, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.holds.destination,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).import_destination,
        };
        let write = self.calls.importer.clone().set_import_destination(destination);
        let parts = self.parts.clone();
        setting.save(self, destination, "Save the import destination", write, &parts, cx);
    }

    /// The row of a switch, with its note.
    fn toggle_row(
        &self,
        control: Control,
        setting: Setting,
        note: Option<SharedString>,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> BoxRow {
        let on = self.shown(setting, cx);
        let pane = cx.weak_entity();
        let row = SettingToggleRow { control, note, on }.row(
            move |on, window, cx| {
                // The switch of a closed pane is not on screen.
                pane.update_unless_released(cx, |pane, cx| pane.turn(setting, on, window, cx));
            },
            theme,
            cx,
        );
        BoxRow::Row(Box::new(row))
    }

    fn identify_row(&self, theme: GpuiTheme, cx: &Context<Self>) -> BoxRow {
        let strings = self.parts.strings.read(cx);
        let title: SharedString =
            text!(strings, Localizable, "Identify automatically").into_owned().into();
        let note: SharedString =
            text!(strings, Localizable, "bae looks up each new album as soon as you add it.")
                .into_owned()
                .into();
        let control = Control::new("settings-identify", title, &self.focuses.identify);
        self.toggle_row(control, Setting::Identify, Some(note), theme, cx)
    }

    /// Identify automatically, then a list of each catalog's sources.
    fn source_lists(&self, window: &mut Window, cx: &mut Context<Self>) -> Vec<GpuiSection> {
        let theme = self.parts.theme.read(cx).theme();
        let identify = vec![self.identify_row(theme, cx)];
        let strings = self.parts.strings.read(cx);
        let footer: SharedString = text!(
            strings,
            Localizable,
            "In each list below, bae asks the top one first, and the next if that finds nothing."
        )
        .into_owned()
        .into();
        let content = GpuiBox { rows: identify, empty: None }
            .element(theme, strings, window, cx)
            .into_any_element();
        let mut sections = vec![GpuiSection {
            eyebrow: None,
            title: None,
            content,
            footer: Some(GpuiNote(footer).element(theme, cx).into_any_element()),
        }];
        let mut catalogs = Vec::new();
        for setting in &self.parts.config.read(cx).lookup_catalogs {
            if !catalogs.contains(&setting.catalog) {
                catalogs.push(setting.catalog);
            }
        }
        sections.extend(catalogs.into_iter().map(|catalog| self.source_list(catalog, window, cx)));
        sections
    }

    /// The section of `catalog`: its sources, discogs.com's key under it while it is on, and what
    /// the catalog is.
    fn source_list(
        &self,
        catalog: BridgeLookupCatalog,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let shown = self.shown_sources(catalog, cx);
        let rows = (0..shown.len())
            .map(|index| self.source_row(catalog, &shown, index, theme, window, cx))
            .collect();
        let strings = self.parts.strings.read(cx);
        let title: SharedString = catalog.name(strings).into_owned().into();
        let words = match catalog {
            BridgeLookupCatalog::MusicBrainz => music_brainz_words(strings),
            BridgeLookupCatalog::Discogs => {
                text!(strings, Core, "ui.gpui.settings.import.discogs_beside_mirror").into_owned()
            }
        };
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        GpuiSection {
            eyebrow: None,
            title: Some(title),
            content,
            footer: Some(self.paragraph(catalog, &words, theme, cx)),
        }
    }

    /// The row of the source at `index` of `shown`, the sources `catalog` lists, which takes a
    /// drop of the catalog's other source.
    fn source_row(
        &self,
        catalog: BridgeLookupCatalog,
        shown: &[BridgeCatalogService],
        index: usize,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> BoxRow {
        let service = shown[index];
        let place = source_place(catalog, service);
        let setting = Setting::Source(catalog, service);
        let on = self.shown(setting, cx);
        let can_change = self
            .parts
            .config
            .read(cx)
            .lookup_catalogs
            .iter()
            .find(|row| row.catalog == catalog && row.service == service)
            .expect("the drawn source is one the config lists")
            .can_change;
        let works =
            self.parts.config.read(cx).discogs_token_status == BridgeDiscogsTokenStatus::Valid;
        let strings = self.parts.strings.read(cx);
        let title: SharedString = match (catalog, service) {
            (_, BridgeCatalogService::Mirror) => {
                text!(strings, Localizable, "bae mirror").into_owned().into()
            }
            (BridgeLookupCatalog::MusicBrainz, BridgeCatalogService::Official) => {
                "musicbrainz.org".into()
            }
            (BridgeLookupCatalog::Discogs, BridgeCatalogService::Official) => "discogs.com".into(),
        };
        let note: SharedString = match (catalog, service) {
            (BridgeLookupCatalog::MusicBrainz, BridgeCatalogService::Mirror) => {
                text!(strings, Localizable, "Updated twice a week.")
            }
            (BridgeLookupCatalog::Discogs, BridgeCatalogService::Mirror) => {
                text!(strings, Localizable, "Updated once a month.")
            }
            (BridgeLookupCatalog::MusicBrainz, BridgeCatalogService::Official) => {
                text!(strings, Localizable, "Has the newest releases, but can be slow.")
            }
            (BridgeLookupCatalog::Discogs, BridgeCatalogService::Official) => {
                if on && works {
                    text!(strings, Localizable, "Has the newest releases, and pictures. Key saved.")
                } else {
                    text!(strings, Localizable, "Has the newest releases, and pictures.")
                }
            }
        }
        .into_owned()
        .into();
        let list = catalog.name(strings);
        let switch_label: SharedString = format!("{title}, {list}").into();
        let grip_label: SharedString =
            text!(strings, Localizable, "Move %@, %@", title.as_ref(), list.as_ref())
                .into_owned()
                .into();
        let ids = [
            ("settings-source-musicbrainz-mirror", "settings-grip-musicbrainz-mirror"),
            ("settings-source-musicbrainz-official", "settings-grip-musicbrainz-official"),
            ("settings-source-discogs-mirror", "settings-grip-discogs-mirror"),
            ("settings-source-discogs-official", "settings-grip-discogs-official"),
        ];
        let (switch_id, grip_id) = ids[place];
        let (moved, turned) = (cx.weak_entity(), cx.weak_entity());
        let mut row: GpuiRow = GpuiGripRow {
            title,
            note,
            grip: Control::new(grip_id, grip_label, &self.focuses.grips[place]),
            switch: Control::new(switch_id, switch_label, &self.focuses.sources[place])
                .enabled(can_change),
            on,
        }
        .row(
            SourceDrag { catalog, service },
            move |step, _, cx| {
                // The grip of a closed pane is not on screen.
                moved.update_unless_released(cx, |pane, cx| {
                    pane.move_source(catalog, service, step, cx)
                });
            },
            move |on, window, cx| {
                // The switch of a closed pane is not on screen.
                turned.update_unless_released(cx, |pane, cx| pane.turn(setting, on, window, cx));
            },
            theme,
            cx,
        );
        row.corners = GpuiBox::corners(index == 0, index + 1 == shown.len());
        let key = (catalog == BridgeLookupCatalog::Discogs
            && service == BridgeCatalogService::Official
            && on)
            .then(|| self.key.update(cx, |key, cx| key.rows(theme, window, cx)))
            .flatten();
        let strings = self.parts.strings.read(cx);
        let direction = bae_gpui_bae_kit::text_direction::TextDirection::translated(strings);
        let row = row.element(theme, strings, cx);
        let key = key.map(|key| key.element(direction, theme, cx));
        let other = move |drag: &SourceDrag| drag.catalog == catalog && drag.service != service;
        let marked = self.target == Some((catalog, service)) && cx.has_active_drag();
        let line = marked.then(|| {
            // The line shows where the dragged row would go: above the first row, below the last.
            div()
                .absolute()
                .left_0()
                .right_0()
                .map(|line| if index == 0 { line.top_0() } else { line.bottom_0() })
                .child(GpuiQueueInsertLine::element(theme))
        });
        let view = div()
            .relative()
            .flex()
            .flex_col()
            .child(row)
            .children(key)
            .children(line)
            .on_drag_move(cx.listener(move |pane, event: &DragMoveEvent<SourceDrag>, _, cx| {
                let over = other(event.drag(cx)) && event.bounds.contains(&event.event.position);
                pane.drag_over((catalog, service), over, cx);
            }))
            .on_drop(cx.listener(move |pane, drag: &SourceDrag, _, cx| {
                pane.drag_over((catalog, service), false, cx);
                if other(drag) {
                    pane.swap(catalog, cx);
                }
            }));
        BoxRow::Control(view.into_any_element())
    }

    /// Identify automatically and each catalog's switch in one box, with discogs.com's key under
    /// the Discogs switch while it is on.
    fn catalog_switches(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let catalogs = self.parts.config.read(cx).lookup_catalogs.clone();
        let mut rows = vec![self.identify_row(theme, cx)];
        for setting in catalogs {
            let (catalog, service) = (setting.catalog, setting.service);
            let setting_of = Setting::Source(catalog, service);
            let on = self.shown(setting_of, cx);
            let works =
                self.parts.config.read(cx).discogs_token_status == BridgeDiscogsTokenStatus::Valid;
            let strings = self.parts.strings.read(cx);
            let title: SharedString =
                text!(strings, Localizable, "Search %@", catalog.name(strings)).into_owned().into();
            let saved: Option<SharedString> =
                (catalog == BridgeLookupCatalog::Discogs && works && on)
                    .then(|| text!(strings, Localizable, "Key saved").into_owned().into());
            let id = match catalog {
                BridgeLookupCatalog::MusicBrainz => "settings-search-musicbrainz",
                BridgeLookupCatalog::Discogs => "settings-search-discogs",
            };
            let focus = &self.focuses.sources[source_place(catalog, service)];
            let control = Control::new(id, title, focus).enabled(setting.can_change);
            rows.push(self.toggle_row(control, setting_of, saved, theme, cx));
            if catalog == BridgeLookupCatalog::Discogs && on {
                let key = self.key.update(cx, |key, cx| key.rows(theme, window, cx));
                rows.extend(key.map(BoxRow::Nested));
            }
        }
        let strings = self.parts.strings.read(cx);
        let footer: SharedString = text!(
            strings,
            Localizable,
            "Searching both MusicBrainz and Discogs helps bae recognise more of your albums automatically."
        )
        .into_owned()
        .into();
        let music_brainz = music_brainz_words(strings);
        let discogs = text!(strings, Core, "ui.gpui.settings.import.discogs_alone").into_owned();
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        let footer = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .child(GpuiNote(footer).element(theme, cx))
            .child(self.paragraph(BridgeLookupCatalog::MusicBrainz, &music_brainz, theme, cx))
            .child(self.paragraph(BridgeLookupCatalog::Discogs, &discogs, theme, cx))
            .into_any_element();
        GpuiSection { eyebrow: None, title: None, content, footer: Some(footer) }
    }

    /// What `catalog` is, in the words of `markdown` with their links, aligned with the labels in
    /// the box over it.
    fn paragraph(
        &self,
        catalog: BridgeLookupCatalog,
        markdown: &str,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        let place = catalog_place(catalog);
        let pane = cx.weak_entity();
        let hover: HoverLink = Rc::new(move |link, over, cx| {
            // A released pane has closed.
            pane.update_unless_released(cx, |pane, cx| pane.hover((place, link), over, cx));
        });
        let hovered = self.hovered.and_then(|(at, link)| (at == place).then_some(link));
        let id = ["settings-about-musicbrainz", "settings-about-discogs"][place];
        let paragraph =
            LinkedParagraph::new(markdown).element(id, theme, hovered, hover, self.open_link());
        div()
            .px(ThemeSpace::GROUP)
            .pt(ThemeSpace::LINE)
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(paragraph),
            )
            .into_any_element()
    }

    /// Opens a link's page. The pane may close before the system answers, and a failure still
    /// shows in the window.
    fn open_link(&self) -> OpenWebPage {
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        web_page_opener(self.calls.open_page.clone(), ui, strings)
    }

    fn hover(&mut self, link: (usize, LinkBox), over: bool, cx: &mut Context<Self>) {
        let hovered = link_under_pointer(self.hovered, link, over);
        if hovered != self.hovered {
            self.hovered = hovered;
            cx.notify();
        }
    }

    /// Import automatically when identified, and where the imports go.
    fn importing(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let syncs = self.config_store.syncs(cx);
        let automatic = self.shown(Setting::ImportWhenIdentified, cx);
        let destination =
            held_or(&self.holds.destination, self.parts.config.read(cx).import_destination);
        let strings = self.parts.strings.read(cx);
        let title: SharedString =
            text!(strings, Localizable, "Import automatically when identified").into_owned().into();
        let note: SharedString = text!(
            strings,
            Localizable,
            "bae adds the album to your library once it is sure of the match."
        )
        .into_owned()
        .into();
        let control = Control::new(
            "settings-import-when-identified",
            title,
            &self.focuses.import_when_identified,
        );
        let mut rows =
            vec![self.toggle_row(control, Setting::ImportWhenIdentified, Some(note), theme, cx)];
        if syncs {
            let pane = cx.weak_entity();
            let select: PopUpChoose<BridgeImportDestination> =
                Rc::new(move |&destination, _, cx| {
                    // The menu of a closed pane is not on screen.
                    pane.update_unless_released(cx, |pane, cx| {
                        pane.choose_destination(destination, cx)
                    });
                });
            let strings = self.parts.strings.read(cx);
            let popup = GpuiImportDestination {
                control: GpuiImportDestination::control(
                    "settings-import-destination",
                    &self.focuses.destination,
                    strings,
                )
                .enabled(automatic),
                destination,
                stack: self.parts.presentations.clone(),
                select,
            }
            .element(theme, strings);
            let mut row = GpuiRow::new(text!(strings, Localizable, "Import to").into_owned());
            row.nested = true;
            row.enabled = automatic;
            row.controls.push(popup.into_any_element());
            rows.push(BoxRow::Row(Box::new(row)));
        }
        let strings = self.parts.strings.read(cx);
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        GpuiSection { eyebrow: None, title: None, content, footer: None }
    }
}

/// What MusicBrainz is, which both editions say.
fn music_brainz_words(strings: &Strings) -> String {
    text!(
        strings,
        Localizable,
        "[MusicBrainz](https://musicbrainz.org) is an open music database that anyone can add to and edit. It needs no account or key."
    )
    .into_owned()
}

impl<H: DesktopServices> Render for GpuiSettingsImport<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let mut sections = if has_mirrors(self.parts.config.read(cx)) {
            self.source_lists(window, cx)
        } else {
            vec![self.catalog_switches(window, cx)]
        };
        sections.push(self.importing(window, cx));
        pane_column("settings-pane-import", sections, theme, cx)
    }
}
