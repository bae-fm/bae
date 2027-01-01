//! The Import pane: where bae looks albums up, the Discogs key, and what bae imports without
//! asking. A build with mirrors has a menu of each catalog's servers, and a build without them has
//! one switch for each catalog. Each control writes through core and shows its choice until the
//! write returns.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::SourceNamed,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCatalogServer, BridgeConfig, BridgeDiscogsTokenStatus, BridgeImportDestination,
    BridgeLookupCatalog, BridgeLookupCatalogSetting, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_views::{
    control::Control, pop_up_entries, view_work_counter::ViewWorkCounter, AlertButtonRole,
    AlertRequest, GpuiPopUpButton, GpuiRow, GpuiSection, PopUpChoose, PopUpEntry, PopUpOption,
};
use bae_gpui_components::{
    link_under_pointer, BoxRow, GpuiBox, GpuiNote, HoverLink, LinkBox, OpenWebPage,
};
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_services::{
    desktop_services::DesktopServices, importer::Importer, ui_store::web_page_opener,
    web_links::OpenPage,
};
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window,
};

use crate::{
    discogs_key::DiscogsKey,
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

/// The catalogs, at their places in the pane's arrays of catalogs.
const CATALOGS: [BridgeLookupCatalog; 2] =
    [BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs];

/// The place of a catalog in [`CATALOGS`].
fn catalog_place(catalog: BridgeLookupCatalog) -> usize {
    match catalog {
        BridgeLookupCatalog::MusicBrainz => 0,
        BridgeLookupCatalog::Discogs => 1,
    }
}

/// How the config says `catalog` is asked.
fn catalog_setting(
    config: &BridgeConfig,
    catalog: BridgeLookupCatalog,
) -> &BridgeLookupCatalogSetting {
    config
        .lookup_catalogs
        .iter()
        .find(|setting| setting.catalog == catalog)
        .expect("the config lists each catalog")
}

/// The server picked for `catalog` in a build with mirrors, which asks every catalog.
fn server_picked(config: &BridgeConfig, catalog: BridgeLookupCatalog) -> BridgeCatalogServer {
    catalog_setting(config, catalog).server.expect("a build with mirrors asks every catalog")
}

/// A setting that a switch turns.
#[derive(Clone, Copy)]
enum Setting {
    Identify,
    /// Whether a build without mirrors asks a catalog at all.
    Catalog(BridgeLookupCatalog),
    ImportWhenIdentified,
}

impl Setting {
    fn stored(self, config: &BridgeConfig) -> bool {
        match self {
            Self::Identify => config.identify_automatically,
            Self::Catalog(catalog) => catalog_setting(config, catalog).server.is_some(),
            Self::ImportWhenIdentified => config.import_when_identified,
        }
    }
}

/// The choices whose writes have not returned.
#[derive(Default)]
struct Holds {
    identify: Option<HeldWhileWriting<bool>>,
    /// Each catalog's switch, at its place in [`CATALOGS`].
    catalogs: [Option<HeldWhileWriting<bool>>; 2],
    /// Each catalog's server, at its place in [`CATALOGS`].
    servers: [Option<HeldWhileWriting<BridgeCatalogServer>>; 2],
    import_when_identified: Option<HeldWhileWriting<bool>>,
    destination: Option<HeldWhileWriting<BridgeImportDestination>>,
}

impl Holds {
    fn switch(&self, setting: Setting) -> &Option<HeldWhileWriting<bool>> {
        match setting {
            Setting::Identify => &self.identify,
            Setting::Catalog(catalog) => &self.catalogs[catalog_place(catalog)],
            Setting::ImportWhenIdentified => &self.import_when_identified,
        }
    }
}

/// The focus of each control of the pane.
struct Focuses {
    identify: FocusHandle,
    /// Each catalog's switch, at its place in [`CATALOGS`].
    catalogs: [FocusHandle; 2],
    /// Each catalog's menu of servers, at its place in [`CATALOGS`].
    servers: [FocusHandle; 2],
    import_when_identified: FocusHandle,
    destination: FocusHandle,
}

pub struct GpuiSettingsImport<H: DesktopServices> {
    parts: SettingsPaneParts,
    config_store: ConfigStore,
    calls: ImportPaneCalls<H>,
    key: Entity<DiscogsKey<H::Settings>>,
    holds: Holds,
    focuses: Focuses,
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
                catalogs: std::array::from_fn(|_| cx.focus_handle()),
                servers: std::array::from_fn(|_| cx.focus_handle()),
                import_when_identified: cx.focus_handle(),
                destination: cx.focus_handle(),
            },
            hovered: None,
            _subscriptions: subscriptions,
        }
    }

    /// Whether the switch of `setting` is on, as the person last chose while a write runs.
    fn shown(&self, setting: Setting, cx: &App) -> bool {
        held_or(self.holds.switch(setting), setting.stored(self.parts.config.read(cx)))
    }

    /// The server `catalog`'s menu shows, as the person last picked while the write runs.
    fn shown_server(&self, catalog: BridgeLookupCatalog, cx: &App) -> BridgeCatalogServer {
        held_or(
            &self.holds.servers[catalog_place(catalog)],
            server_picked(self.parts.config.read(cx), catalog),
        )
    }

    /// Turns a switch. Turning Discogs off with a key saved asks first, since that clears the key.
    fn turn(&mut self, setting: Setting, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let discogs = matches!(setting, Setting::Catalog(BridgeLookupCatalog::Discogs));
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
            let discogs = BridgeLookupCatalog::Discogs;
            let chosen =
                pane.update(cx, |pane, cx| pane.choose(Setting::Catalog(discogs), false, cx));
            if chosen.is_err() {
                let write = importer.clone().set_catalog_enabled(discogs, false);
                parts.send("Save a catalog's switch", write, cx);
            }
        });
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Turn off Discogs?");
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
            Setting::Catalog(catalog) => {
                let switch = match catalog_place(catalog) {
                    0 => Self::catalog_switch::<0>(),
                    _ => Self::catalog_switch::<1>(),
                };
                let write = importer.set_catalog_enabled(catalog, on);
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

    /// The setting that the switch of the catalog at `PLACE` in [`CATALOGS`] writes.
    fn catalog_switch<const PLACE: usize>() -> SettingWrite<Self, bool> {
        SettingWrite {
            held: |pane: &mut Self| &mut pane.holds.catalogs[PLACE],
            stored: |pane: &Self, cx| {
                Setting::Catalog(CATALOGS[PLACE]).stored(pane.parts.config.read(cx))
            },
        }
    }

    /// Asks `catalog` at `server`.
    fn pick_server(
        &mut self,
        catalog: BridgeLookupCatalog,
        server: BridgeCatalogServer,
        cx: &mut Context<Self>,
    ) {
        let pick = match catalog_place(catalog) {
            0 => Self::server_pick::<0>(),
            _ => Self::server_pick::<1>(),
        };
        let write = self.calls.importer.clone().set_catalog_server(catalog, server);
        let parts = self.parts.clone();
        pick.save(self, server, "Save a catalog's server", write, &parts, cx);
    }

    /// The server of the catalog at `PLACE` in [`CATALOGS`].
    fn server_pick<const PLACE: usize>() -> SettingWrite<Self, BridgeCatalogServer> {
        SettingWrite {
            held: |pane: &mut Self| &mut pane.holds.servers[PLACE],
            stored: |pane: &Self, cx| server_picked(pane.parts.config.read(cx), CATALOGS[PLACE]),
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

    /// Identify automatically, then a box for each catalog's server.
    fn server_menus(&self, window: &mut Window, cx: &mut Context<Self>) -> Vec<GpuiSection> {
        let theme = self.parts.theme.read(cx).theme();
        let identify = vec![self.identify_row(theme, cx)];
        let mut sections =
            vec![Self::section(identify, theme, self.parts.strings.read(cx), window, cx)];
        sections.extend(CATALOGS.map(|catalog| self.server_box(catalog, theme, window, cx)));
        sections
    }

    /// A section of one box of `rows`, with no heading or footer.
    fn section(
        rows: Vec<BoxRow>,
        theme: GpuiTheme,
        strings: &Strings,
        window: &Window,
        cx: &App,
    ) -> GpuiSection {
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        GpuiSection { eyebrow: None, title: None, content, footer: None }
    }

    /// The box of `catalog`: the menu of its servers, and discogs.com's key under it while
    /// discogs.com is picked. The Discogs box says under it what discogs.com adds to browsing.
    fn server_box(
        &self,
        catalog: BridgeLookupCatalog,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let picked = self.shown_server(catalog, cx);
        let mut rows = vec![self.server_row(catalog, picked, theme, cx)];
        if catalog == BridgeLookupCatalog::Discogs && picked == BridgeCatalogServer::Official {
            rows.extend(self.key.update(cx, |key, cx| key.rows(theme, window, cx)));
        }
        let strings = self.parts.strings.read(cx);
        let mut section = Self::section(rows, theme, strings, window, cx);
        if catalog == BridgeLookupCatalog::Discogs {
            let note = text!(
                strings,
                Localizable,
                "With discogs.com, you can also browse Discogs’ pictures of albums and people."
            );
            let note = GpuiNote(note.into_owned().into()).element(theme, cx);
            section.footer = Some(note.into_any_element());
        }
        section
    }

    /// The row of the menu of `catalog`'s two servers.
    fn server_row(
        &self,
        catalog: BridgeLookupCatalog,
        picked: BridgeCatalogServer,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> BoxRow {
        let strings = self.parts.strings.read(cx);
        let (id, title) = match catalog {
            BridgeLookupCatalog::MusicBrainz => {
                ("settings-server-musicbrainz", text!(strings, Localizable, "MusicBrainz server"))
            }
            BridgeLookupCatalog::Discogs => {
                ("settings-server-discogs", text!(strings, Localizable, "Discogs server"))
            }
        };
        let title: SharedString = title.into_owned().into();
        let site = match catalog {
            BridgeLookupCatalog::MusicBrainz => "musicbrainz.org",
            BridgeLookupCatalog::Discogs => "discogs.com",
        };
        let choices: [(BridgeCatalogServer, SharedString); 2] = [
            (
                BridgeCatalogServer::Mirror,
                text!(strings, Localizable, "bae mirror").into_owned().into(),
            ),
            (BridgeCatalogServer::Official, site.into()),
        ];
        let value = choices
            .iter()
            .find(|(server, _)| *server == picked)
            .expect("the menu lists each server")
            .1
            .clone();
        let pane = cx.weak_entity();
        let select: PopUpChoose<BridgeCatalogServer> = Rc::new(move |&server, _, cx| {
            // The menu of a closed pane is not on screen.
            pane.update_unless_released(cx, |pane, cx| pane.pick_server(catalog, server, cx));
        });
        let focus = &self.focuses.servers[catalog_place(catalog)];
        let popup = GpuiPopUpButton {
            control: Control::new(id, title.clone(), focus),
            value,
            entries: Rc::new(move |_| {
                let options = choices
                    .iter()
                    .map(|(value, title)| {
                        PopUpEntry::Option(PopUpOption {
                            value: *value,
                            title: title.clone(),
                            detail: None,
                        })
                    })
                    .collect();
                pop_up_entries(options, &picked, select.clone())
            }),
            native: false,
            width: None,
            stack: self.parts.presentations.clone(),
            theme,
        };
        let mut row = GpuiRow::new(title);
        row.controls.push(popup.into_any_element());
        BoxRow::Row(Box::new(row))
    }

    /// Identify automatically and each catalog's switch in one box, with Discogs's key under the
    /// Discogs switch while it is on.
    fn catalog_switches(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let catalogs = self.parts.config.read(cx).lookup_catalogs.clone();
        let mut rows = vec![self.identify_row(theme, cx)];
        for setting in catalogs {
            let catalog = setting.catalog;
            let switch = Setting::Catalog(catalog);
            let on = self.shown(switch, cx);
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
            let focus = &self.focuses.catalogs[catalog_place(catalog)];
            let control = Control::new(id, title, focus).enabled(setting.can_switch);
            rows.push(self.toggle_row(control, switch, saved, theme, cx));
            if catalog == BridgeLookupCatalog::Discogs && on {
                rows.extend(self.key.update(cx, |key, cx| key.rows(theme, window, cx)));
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
        let home = self.config_store.home().read(cx).clone();
        let chooses_destination = self.config_store.chooses_import_destination(cx);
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
        if chooses_destination {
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
                home,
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

/// What MusicBrainz is.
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
        let mut sections = if self.parts.config.read(cx).has_mirrors {
            self.server_menus(window, cx)
        } else {
            vec![self.catalog_switches(window, cx)]
        };
        sections.push(self.importing(window, cx));
        pane_column("settings-pane-import", sections, theme, cx)
    }
}
