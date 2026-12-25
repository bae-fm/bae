//! The Import pane: which catalogs bae looks albums up in and the Discogs key, and what bae imports
//! without asking. Each control writes through core and shows its choice until the write returns.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::SourceNamed, strings::Strings, text, text_direction::TextDirection,
    theme::GpuiTheme, BridgeConfig, BridgeDiscogsTokenStatus, BridgeImportDestination,
    BridgeLookupCatalog, BridgeSourceAvailability, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AlertButtonRole, AlertRequest,
    AnchorBounds, GpuiRow, GpuiSection, PopUpChoose,
};
use bae_gpui_components::{BoxRow, GpuiBox, GpuiNote};
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_services::{
    desktop_services::DesktopServices, importer::Importer, web_links::OpenPage,
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, Render, SharedString,
    Subscription, Window,
};

use crate::{
    discogs_key::DiscogsKey,
    info_tip::{about, open_info, GpuiInfoTip},
    pane_column::pane_column,
    setting_toggle_row::SettingToggleRow,
    setting_write::{held_or, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
};

/// What the Import pane calls, and what opens the pages its ⓘs link to.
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

/// Whether the switch that searches `catalog` is on, key or no key.
pub(crate) fn is_searched(config: &BridgeConfig, catalog: BridgeLookupCatalog) -> bool {
    config.lookup_catalogs.iter().any(|setting| {
        setting.catalog == catalog && setting.availability != BridgeSourceAvailability::Off
    })
}

/// A setting that a switch turns.
#[derive(Clone, Copy)]
enum Setting {
    Identify,
    Catalog(BridgeLookupCatalog),
    ImportWhenIdentified,
}

impl Setting {
    fn stored(self, config: &BridgeConfig) -> bool {
        match self {
            Self::Identify => config.identify_automatically,
            Self::Catalog(catalog) => is_searched(config, catalog),
            Self::ImportWhenIdentified => config.import_when_identified,
        }
    }
}

/// The choices whose writes have not returned.
#[derive(Default)]
struct Holds {
    identify: Option<HeldWhileWriting<bool>>,
    music_brainz: Option<HeldWhileWriting<bool>>,
    discogs: Option<HeldWhileWriting<bool>>,
    import_when_identified: Option<HeldWhileWriting<bool>>,
    destination: Option<HeldWhileWriting<BridgeImportDestination>>,
}

impl Holds {
    fn switch(&self, setting: Setting) -> &Option<HeldWhileWriting<bool>> {
        match setting {
            Setting::Identify => &self.identify,
            Setting::Catalog(BridgeLookupCatalog::MusicBrainz) => &self.music_brainz,
            Setting::Catalog(BridgeLookupCatalog::Discogs) => &self.discogs,
            Setting::ImportWhenIdentified => &self.import_when_identified,
        }
    }
}

/// The focus of each control of the pane.
struct Focuses {
    identify: FocusHandle,
    music_brainz: FocusHandle,
    discogs: FocusHandle,
    about_music_brainz: FocusHandle,
    about_discogs: FocusHandle,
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
    about_music_brainz: AnchorBounds,
    about_discogs: AnchorBounds,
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
                music_brainz: cx.focus_handle(),
                discogs: cx.focus_handle(),
                about_music_brainz: cx.focus_handle(),
                about_discogs: cx.focus_handle(),
                import_when_identified: cx.focus_handle(),
                destination: cx.focus_handle(),
            },
            about_music_brainz: AnchorBounds::default(),
            about_discogs: AnchorBounds::default(),
            _subscriptions: subscriptions,
        }
    }

    /// Whether the switch of `setting` is on, as the person last chose while a write runs.
    fn shown(&self, setting: Setting, cx: &App) -> bool {
        held_or(self.holds.switch(setting), setting.stored(self.parts.config.read(cx)))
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
                let write = importer.clone().set_metadata_source_enabled(discogs, false);
                parts.send("Save a catalog's switch", write, cx);
            }
        });
        let strings = self.parts.strings.read(cx);
        let request = AlertRequest::confirmation(
            text!(strings, Localizable, "Turn off Discogs?").into_owned().into(),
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
                let switch = match catalog {
                    BridgeLookupCatalog::MusicBrainz => SettingWrite {
                        held: |pane: &mut Self| &mut pane.holds.music_brainz,
                        stored: |pane: &Self, cx| {
                            Setting::Catalog(BridgeLookupCatalog::MusicBrainz)
                                .stored(pane.parts.config.read(cx))
                        },
                    },
                    BridgeLookupCatalog::Discogs => SettingWrite {
                        held: |pane: &mut Self| &mut pane.holds.discogs,
                        stored: |pane: &Self, cx| {
                            Setting::Catalog(BridgeLookupCatalog::Discogs)
                                .stored(pane.parts.config.read(cx))
                        },
                    },
                };
                let write = importer.set_metadata_source_enabled(catalog, on);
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

    fn choose_destination(&mut self, destination: BridgeImportDestination, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.holds.destination,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).import_destination,
        };
        let write = self.calls.importer.clone().set_import_destination(destination);
        let parts = self.parts.clone();
        setting.save(self, destination, "Save the import destination", write, &parts, cx);
    }

    /// The row of a switch, with its note and its ⓘ.
    #[expect(clippy::too_many_arguments, reason = "each names one part of the row")]
    fn toggle_row(
        &self,
        control: Control,
        setting: Setting,
        note: Option<SharedString>,
        info: Option<AnyElement>,
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> BoxRow {
        let on = self.shown(setting, cx);
        let pane = cx.weak_entity();
        let row = SettingToggleRow { control, note, info, on }.row(
            move |on, window, cx| {
                // The switch of a closed pane is not on screen.
                pane.update_unless_released(cx, |pane, cx| pane.turn(setting, on, window, cx));
            },
            direction,
            theme,
            cx,
        );
        BoxRow::Row(Box::new(row))
    }

    /// The ⓘ beside the switch of `catalog`, which also opens while the switch is off.
    fn info_tip(
        &self,
        catalog: BridgeLookupCatalog,
        strings: &Strings,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let (id, focus, anchor) = match catalog {
            BridgeLookupCatalog::MusicBrainz => (
                "settings-about-musicbrainz",
                &self.focuses.about_music_brainz,
                &self.about_music_brainz,
            ),
            BridgeLookupCatalog::Discogs => {
                ("settings-about-discogs", &self.focuses.about_discogs, &self.about_discogs)
            }
        };
        let (parts, open_page) = (self.parts.clone(), self.calls.open_page.clone());
        let tip = GpuiInfoTip {
            control: Control::new(id, about(catalog, strings), focus),
            anchor: anchor.clone(),
            theme,
        };
        tip.element(
            move |button, window, cx| {
                open_info(catalog, button, &parts, open_page.clone(), window, cx)
            },
            cx,
        )
    }

    /// Identify automatically, the catalogs' switches and the Discogs key under Search Discogs.
    fn identification(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let catalogs = self.parts.config.read(cx).lookup_catalogs.clone();
        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let title: SharedString =
            text!(strings, Localizable, "Identify automatically").into_owned().into();
        let note: SharedString =
            text!(strings, Localizable, "bae looks up each new album as soon as you add it.")
                .into_owned()
                .into();
        let footer: SharedString = text!(
            strings,
            Localizable,
            "Searching both MusicBrainz and Discogs helps bae recognise more of your albums automatically."
        )
        .into_owned()
        .into();
        let control = Control::new("settings-identify", title, &self.focuses.identify);
        let mut rows = vec![self.toggle_row(
            control,
            Setting::Identify,
            Some(note),
            None,
            direction,
            theme,
            cx,
        )];
        for setting in catalogs {
            let catalog = setting.catalog;
            let setting_of = Setting::Catalog(catalog);
            let strings = self.parts.strings.read(cx);
            let title: SharedString =
                text!(strings, Localizable, "Search %@", catalog.name(strings)).into_owned().into();
            let (id, focus) = match catalog {
                BridgeLookupCatalog::MusicBrainz => {
                    ("settings-search-musicbrainz", &self.focuses.music_brainz)
                }
                BridgeLookupCatalog::Discogs => ("settings-search-discogs", &self.focuses.discogs),
            };
            let works =
                self.parts.config.read(cx).discogs_token_status == BridgeDiscogsTokenStatus::Valid;
            let saved: Option<SharedString> =
                (catalog == BridgeLookupCatalog::Discogs && works && self.shown(setting_of, cx))
                    .then(|| text!(strings, Localizable, "Key saved").into_owned().into());
            let info = self.info_tip(catalog, strings, theme, cx);
            let control = Control::new(id, title, focus).enabled(setting.can_change);
            rows.push(self.toggle_row(
                control,
                setting_of,
                saved,
                Some(info),
                direction,
                theme,
                cx,
            ));
            if catalog == BridgeLookupCatalog::Discogs {
                let key = self.key.update(cx, |key, cx| key.rows(theme, window, cx));
                rows.extend(key.map(BoxRow::Nested));
            }
        }
        let strings = self.parts.strings.read(cx);
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        GpuiSection {
            eyebrow: None,
            title: None,
            content,
            footer: Some(GpuiNote(footer).element(theme, cx).into_any_element()),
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
        let direction = TextDirection::translated(strings);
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
        let mut rows = vec![self.toggle_row(
            control,
            Setting::ImportWhenIdentified,
            Some(note),
            None,
            direction,
            theme,
            cx,
        )];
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

impl<H: DesktopServices> Render for GpuiSettingsImport<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let identification = self.identification(window, cx);
        let importing = self.importing(window, cx);
        pane_column("settings-pane-import", vec![identification, importing], theme, cx)
    }
}
