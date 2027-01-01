//! What the Sync page shows in place of the cloud home while this computer keeps the library.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, FactList, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    unless_released::UpdateUnlessReleased,
    BridgeConnectAddress, BridgeDiscovery, BridgeError, BridgeExternalAddressOutcome,
    BridgeFirewallBlock, BridgeKeptHere, BridgeNetworkChoice, BridgeNotServing,
    BridgeServedNetwork, BridgeServing, HeldWhileWriting,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, pop_up_entries, view_work_counter::ViewWorkCounter,
    FailureNotice, GpuiNotice, GpuiPopUpButton, GpuiRow, GpuiSection, NoticeAction, NoticeButtons,
    NoticeHeading, NoticeLook, NoticeRow, PopUpChoose, PopUpEntry, PopUpOption, RowText,
    WindowAction,
};
use bae_gpui_components::{
    AddressUser, BoxRow, CommittedTextField, GpuiBox, GpuiNote, GpuiPortField, GpuiServedAddresses,
    ServedAddress,
};
use bae_gpui_form_fields::{EditorOptions, InputKind};
use bae_gpui_services::{
    commit_fields::{FieldNotStored, Stored},
    library_keeping::LibraryKeeping,
    network_names::{NetworkNamesRead, ReadNetworkNames},
    windows_security::OpenWindowsSecurity,
};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, ElementId, Entity, FocusHandle, IntoElement,
    ParentElement, Pixels, Render, SharedString, Styled, Subscription, Task, WeakEntity, Window,
};

use crate::{
    setting_write::{held_or, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
};

/// The external address field's width, as the board draws it.
const ADDRESS_FIELD_WIDTH: Pixels = px(200.);

/// An address of the form that the field takes, the same in each language.
const SAMPLE_ADDRESS: &str = "music.example.com";

/// The networks core last listed, and the interfaces whose names the section shows.
type AskedNetworks = (Option<Vec<BridgeNetworkChoice>>, Vec<String>);

/// What the section calls and asks the system.
pub struct KeptHereCalls<K> {
    pub keeping: Arc<K>,
    pub network_names: ReadNetworkNames,
    pub open_windows_security: OpenWindowsSecurity,
}

impl<K> Clone for KeptHereCalls<K> {
    fn clone(&self) -> Self {
        Self {
            keeping: self.keeping.clone(),
            network_names: self.network_names.clone(),
            open_windows_security: self.open_windows_security.clone(),
        }
    }
}

/// How the library's other devices connect to this computer: the network, with the addresses they
/// connect at, the port and the address for devices away from home. What stops them stands at its
/// row, or in a notice under the box.
pub struct GpuiKeptHere<K> {
    parts: SettingsPaneParts,
    calls: KeptHereCalls<K>,
    kept: BridgeKeptHere,
    /// The names of the networks to choose from.
    names: Entity<NetworkNamesRead<AskedNetworks>>,
    port: Entity<CommittedTextField>,
    address: Entity<CommittedTextField>,
    /// The port field's last text was no port.
    port_refused: bool,
    /// The address field's last text was no address.
    address_refused: bool,
    /// The chosen network while its write has not returned.
    held_network: Option<HeldWhileWriting<BridgeServedNetwork>>,
    network_focus: FocusHandle,
    /// The open of Windows Security, until Windows answers.
    opening: Task<()>,
    _subscriptions: [Subscription; 5],
}

impl<K: LibraryKeeping> GpuiKeptHere<K> {
    pub fn new(
        parts: SettingsPaneParts,
        calls: KeptHereCalls<K>,
        kept: BridgeKeptHere,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let port = Self::port_field(&parts, &calls.keeping, kept.port, window, cx);
        let address = Self::address_field(&parts, &calls.keeping, &kept, window, cx);
        let names = cx.new(|_| NetworkNamesRead::new(calls.network_names.clone()));
        let subscriptions = [
            cx.observe(&parts.strings, |view, _, cx| view.show(cx)),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&names, |_, _, cx| cx.notify()),
            cx.observe(&port, |view, _, cx| view.show(cx)),
            cx.observe(&address, |view, _, cx| view.show(cx)),
        ];
        let mut view = Self {
            parts,
            calls,
            kept,
            names,
            port,
            address,
            port_refused: false,
            address_refused: false,
            held_network: None,
            network_focus: cx.focus_handle(),
            opening: Task::ready(()),
            _subscriptions: subscriptions,
        };
        view.show(cx);
        view
    }

    fn port_field(
        parts: &SettingsPaneParts,
        keeping: &Arc<K>,
        port: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<CommittedTextField> {
        let (saving, keeping) = (parts.clone(), keeping.clone());
        let view = cx.weak_entity();
        GpuiPortField::stored(
            "sync-kept-here-port",
            port.to_string(),
            parts.theme.clone(),
            &parts.strings,
            move |text, _, cx| {
                let port = text.parse::<u16>().ok().filter(|port| *port > 0);
                // A released section has left the page with its field.
                view.update_unless_released(cx, |view, _| view.port_refused = port.is_none());
                let Some(port) = port else { return Task::ready(Err(FieldNotStored)) };
                let write = keeping.clone().set_port(port);
                let (mut sent, report) = (saving.command(), saving.report.clone());
                cx.spawn(async move |cx| {
                    sent.run(write).await.map_err(|error| {
                        cx.update(|cx| report("Save the port devices connect on", &error, cx));
                        FieldNotStored
                    })
                })
            },
            window,
            cx,
        )
    }

    fn address_field(
        parts: &SettingsPaneParts,
        keeping: &Arc<K>,
        kept: &BridgeKeptHere,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<CommittedTextField> {
        let (saving, keeping) = (parts.clone(), keeping.clone());
        let view = cx.weak_entity();
        let options = EditorOptions {
            id: "sync-kept-here-address".into(),
            label: SharedString::default(),
            placeholder: SAMPLE_ADDRESS.into(),
            input: InputKind::Text,
        };
        let save = move |text: String, _: &mut Window, cx: &mut App| {
            let write = keeping.clone().set_external_address(text);
            let (saving, view) = (saving.clone(), view.clone());
            cx.spawn(async move |cx| {
                let outcome = saving.command().run(write).await;
                cx.update(|cx| Self::address_answered(&view, &saving, outcome, cx))
            })
        };
        let (strings, theme) = (parts.strings.clone(), parts.theme.clone());
        let stored = external(kept);
        cx.new(|cx| {
            let mut field =
                CommittedTextField::new(options, stored, strings, theme, save, window, cx);
            // An address is wrong until it is whole.
            field.save_only_when_finished();
            field
        })
    }

    fn address_answered(
        view: &WeakEntity<Self>,
        parts: &SettingsPaneParts,
        outcome: Result<BridgeExternalAddressOutcome, BridgeError>,
        cx: &mut App,
    ) -> Stored {
        let refused = matches!(outcome, Ok(BridgeExternalAddressOutcome::NotAnAddress));
        // A released section has left the page with its field.
        view.update_unless_released(cx, |view, _| view.address_refused = refused);
        match outcome {
            Ok(BridgeExternalAddressOutcome::Saved) => Ok(()),
            Ok(BridgeExternalAddressOutcome::NotAnAddress) => Err(FieldNotStored),
            Err(error) => {
                (parts.report)("Save the address for devices away from home", &error, cx);
                Err(FieldNotStored)
            }
        }
    }

    /// Takes what core says now.
    pub fn take(&mut self, kept: BridgeKeptHere, window: &mut Window, cx: &mut Context<Self>) {
        self.port.update(cx, |field, cx| field.update_stored(kept.port.to_string(), window, cx));
        self.address.update(cx, |field, cx| field.update_stored(external(&kept), window, cx));
        self.kept = kept;
        self.show(cx);
    }

    /// Marks the fields whose values are wrong, names them in the app's language, and reads the
    /// names of networks that changed.
    fn show(&mut self, cx: &mut Context<Self>) {
        let port_wrong = self.port_is_refused(cx) || self.port_is_taken();
        let port = self.port.read(cx).editor().clone();
        port.update(cx, |editor, cx| editor.set_invalid(port_wrong, cx));
        let address_wrong = self.address_is_refused(cx);
        let strings = self.parts.strings.read(cx);
        let label: SharedString =
            text!(strings, Localizable, "External address").into_owned().into();
        let address = self.address.read(cx).editor().clone();
        address.update(cx, |editor, cx| {
            editor.set_words(label, SAMPLE_ADDRESS.into(), cx);
            editor.set_invalid(address_wrong, cx);
        });
        let networks = self.kept.networks.clone();
        let interfaces = match (&networks, &self.kept.network) {
            (Some(networks), _) => {
                networks.iter().map(|network| network.interface.clone()).collect()
            }
            (None, BridgeServedNetwork::Interface { interface }) => vec![interface.clone()],
            (None, BridgeServedNetwork::Every) => Vec::new(),
        };
        let asked = (networks, interfaces.clone());
        self.names.update(cx, |names, cx| names.ask(asked, interfaces, cx));
        cx.notify();
    }

    /// The port field shows a text that is no port.
    fn port_is_refused(&self, cx: &App) -> bool {
        self.port_refused && self.port.read(cx).is_refused()
    }

    /// The address field shows a text that is no address.
    fn address_is_refused(&self, cx: &App) -> bool {
        self.address_refused && self.address.read(cx).is_refused()
    }

    fn port_is_taken(&self) -> bool {
        matches!(
            self.kept.serving,
            BridgeServing::NotRunning { reason: BridgeNotServing::PortTaken }
        )
    }

    fn choose_network(&mut self, network: BridgeServedNetwork, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |view: &mut Self| &mut view.held_network,
            stored: |view: &Self, _| view.kept.network.clone(),
        };
        let write = self.calls.keeping.clone().set_network(network.clone());
        let parts = self.parts.clone();
        setting.save(self, network, "Save the network devices connect on", write, &parts, cx);
    }

    // The network

    /// The *Available on* row: the networks that devices connect on, and the addresses they
    /// connect at.
    fn network_row(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiRow {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Available on").into_owned();
        let mut row = GpuiRow::new(title.clone());
        match &self.kept.serving {
            BridgeServing::Running { addresses, firewall } => {
                let addresses = self.reachable(addresses, firewall.as_ref(), cx);
                if !addresses.is_empty() {
                    let addresses = GpuiServedAddresses { user: AddressUser::Devices, addresses };
                    row.note_view = Some(addresses.element(theme, &self.parts.strings, window, cx));
                }
            }
            BridgeServing::NotRunning { reason: BridgeNotServing::NetworkGone { interface } } => {
                let name = self.names.read(cx).name(interface);
                let line = text!(strings, Localizable, "%@ is not connected", name).into_owned();
                row.note = Some(problem(line, StatusTone::Warning));
            }
            BridgeServing::NotRunning { reason: BridgeNotServing::NoNetwork } => {
                let line = text!(strings, Localizable, "No network is connected").into_owned();
                row.note = Some(problem(line, StatusTone::Warning));
            }
            BridgeServing::NotRunning {
                reason: BridgeNotServing::PortTaken | BridgeNotServing::Failed { .. },
            } => {}
        }
        row.controls.push(self.network_pop_up(title, theme, cx));
        row
    }

    /// The addresses that the firewall lets devices connect at.
    fn reachable(
        &self,
        addresses: &[BridgeConnectAddress],
        firewall: Option<&BridgeFirewallBlock>,
        cx: &App,
    ) -> Vec<ServedAddress> {
        let blocked = |interface: &String| match firewall {
            None => false,
            Some(BridgeFirewallBlock::EveryNetwork) => true,
            Some(BridgeFirewallBlock::SomeNetworks { interfaces }) => {
                interfaces.contains(interface)
            }
        };
        let open = addresses.iter().filter(|address| !blocked(&address.interface));
        open.map(|address| ServedAddress {
            url: address.address.clone().into(),
            network: Some(self.names.read(cx).name(&address.interface).to_owned().into()),
        })
        .collect()
    }

    fn network_pop_up(
        &self,
        title: String,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.parts.strings.read(cx);
        let names = self.names.read(cx);
        let every: SharedString = text!(strings, Localizable, "Every network").into_owned().into();
        let chosen = held_or(&self.held_network, self.kept.network.clone());
        let value = match &chosen {
            BridgeServedNetwork::Every => every.clone(),
            BridgeServedNetwork::Interface { interface } => names.name(interface).to_owned().into(),
        };
        let networks: Vec<(BridgeServedNetwork, SharedString)> = match &self.kept.networks {
            Some(networks) => networks
                .iter()
                .map(|network| {
                    let interface = network.interface.clone();
                    let name = names.name(&network.interface);
                    let title = network_title(network, name, strings);
                    (BridgeServedNetwork::Interface { interface }, title.into())
                })
                .collect(),
            // The networks could not be read, and the one the person chose stays chosen.
            None => match &chosen {
                BridgeServedNetwork::Interface { .. } => vec![(chosen.clone(), value.clone())],
                BridgeServedNetwork::Every => Vec::new(),
            },
        };
        let choose: PopUpChoose<BridgeServedNetwork> =
            Rc::new(cx.listener(|view, network: &BridgeServedNetwork, _, cx| {
                view.choose_network(network.clone(), cx)
            }));
        GpuiPopUpButton {
            control: Control::new("sync-kept-here-network", title, &self.network_focus),
            value,
            entries: Rc::new(move |_| {
                let option = |(value, title): (BridgeServedNetwork, SharedString)| {
                    PopUpEntry::Option(PopUpOption { title, value, detail: None })
                };
                let mut entries = vec![option((BridgeServedNetwork::Every, every.clone()))];
                if !networks.is_empty() {
                    entries.push(PopUpEntry::Divider);
                    entries.extend(networks.iter().cloned().map(option));
                }
                pop_up_entries(entries, &chosen, choose.clone())
            }),
            native: false,
            width: None,
            stack: self.parts.presentations.clone(),
            theme,
        }
        .into_any_element()
    }

    // The port and the address for devices away from home

    fn port_row(&self, window: &Window, cx: &App) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let mut row = GpuiRow::new(text!(strings, Localizable, "Port").into_owned());
        let wrong = if self.port_is_refused(cx) {
            Some(text!(strings, Localizable, "Use a number from 1 to 65535"))
        } else if self.port_is_taken() {
            Some(text!(strings, Localizable, "Another app is using this port"))
        } else {
            None
        };
        row.note = wrong.map(|line| problem(line.into_owned(), StatusTone::Danger));
        row.controls.push(GpuiPortField::element(self.port.clone(), window).into_any_element());
        row
    }

    fn address_row(&self, cx: &App) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let mut row = GpuiRow::new(text!(strings, Localizable, "External address").into_owned());
        let port = self.kept.port.to_string();
        row.note = Some(if self.address_is_refused(cx) {
            let line = text!(
                strings,
                Localizable,
                "Enter an address such as music.example.com or 203.0.113.5:%@.",
                port
            );
            problem(line.into_owned(), StatusTone::Danger)
        } else if self.kept.external.is_none() {
            text!(strings, Core, "ui.gpui.settings.kept_here.forward_port", port)
                .into_owned()
                .into()
        } else {
            text!(strings, Localizable, "For devices away from home").into_owned().into()
        });
        let field = div().w(ADDRESS_FIELD_WIDTH).child(self.address.clone());
        row.controls.push(field.into_any_element());
        row
    }

    // What stops devices

    /// The problems that no row shows.
    fn notices(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let firewall = match &self.kept.serving {
            BridgeServing::NotRunning { reason: BridgeNotServing::Failed { detail } } => {
                let retry = Some(self.retry(cx));
                return vec![cannot_listen(&self.parts, detail, retry, theme, window, cx)];
            }
            BridgeServing::NotRunning { .. } => return Vec::new(),
            BridgeServing::Running { firewall, .. } => firewall.clone(),
        };
        let firewall_notice =
            firewall.as_ref().map(|block| self.firewall_notice(block, theme, window, cx));
        // While the firewall blocks each network no device connects, found or not.
        let found = firewall != Some(BridgeFirewallBlock::EveryNetwork);
        let not_found = found.then(|| self.not_found_notice(theme, window, cx)).flatten();
        firewall_notice.into_iter().chain(not_found).collect()
    }

    fn firewall_notice(
        &self,
        block: &BridgeFirewallBlock,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        const ID: &str = "sync-kept-here-firewall";
        let focus = kept_focus((ElementId::from(ID), "open-focus"), window, cx);
        let strings = self.parts.strings.read(cx);
        let (title, advice, tone) = match block {
            BridgeFirewallBlock::EveryNetwork => (
                text!(strings, Core, "ui.gpui.settings.kept_here.firewall"),
                text!(strings, Core, "ui.gpui.settings.kept_here.firewall_fix"),
                StatusTone::Danger,
            ),
            BridgeFirewallBlock::SomeNetworks { interfaces } => {
                let names = self.names.read(cx);
                let names = interfaces.iter().map(|interface| Some(names.name(interface)));
                let networks = FactList::joined(names, strings);
                (
                    text!(
                        strings,
                        Core,
                        "ui.gpui.settings.kept_here.firewall_on_networks",
                        networks
                    ),
                    text!(strings, Core, "ui.gpui.settings.kept_here.firewall_on_networks_fix"),
                    StatusTone::Warning,
                )
            }
        };
        let heading = NoticeHeading::Titled {
            title: title.into_owned().into(),
            advice: Some(advice.into_owned().into()),
            listed: Vec::new(),
        };
        let mut notice = GpuiNotice::new(ID, heading, tone, buttons_below());
        let label = text!(strings, Core, "ui.gpui.settings.kept_here.open_windows_security");
        let view = cx.weak_entity();
        notice.action = Some(NoticeAction::new(
            Control::new("sync-open-windows-security", label.into_owned(), &focus),
            move |window, cx| {
                // The section of a pressed button is on the page.
                view.update_unless_released(cx, |view, cx| view.open_windows_security(window, cx));
            },
        ));
        notice.element(theme, strings, cx)
    }

    fn open_windows_security(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let opened = (self.calls.open_windows_security)(window, cx);
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        let window = window.window_handle().window_id();
        self.opening = cx.spawn(async move |_, cx| {
            let Err(failure) = opened.await else { return };
            cx.update(|cx| {
                let error = DisplayError::new(failure.message(strings.read(cx)).into_owned());
                ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
            });
        });
    }

    /// Devices on the local network don't find this computer by themselves.
    fn not_found_notice(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        const ID: &str = "sync-kept-here-not-found";
        let detail = match &self.kept.discovery {
            BridgeDiscovery::Announced | BridgeDiscovery::Nowhere => return None,
            // macOS alone refuses an app the local network, and its refusal has no more to say.
            BridgeDiscovery::NotAllowed => None,
            BridgeDiscovery::Failed { detail } => Some(detail.clone()),
        };
        let retry = self.retry(cx);
        let retry_focus = kept_focus((ElementId::from(ID), "retry-focus"), window, cx);
        let details_focus = kept_focus((ElementId::from(ID), "details-focus"), window, cx);
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Core, "ui.gpui.settings.kept_here.may_not_find").into_owned();
        let advice = text!(
            strings,
            Localizable,
            "bae could not announce it on your local network. A device that knows its address still connects."
        );
        let error = DisplayError { detail, ..DisplayError::new(title.clone()) };
        let mut notice = FailureNotice {
            id: ID,
            title: Some(title.into()),
            error: &error,
            look: buttons_below(),
            retry: Some((retry, &retry_focus)),
            details_focus,
        }
        .notice_advised(
            advice.into_owned().into(),
            self.parts.presentations.downgrade(),
            &self.parts.strings,
            cx,
        );
        notice.tone = StatusTone::Warning;
        Some(notice.element(theme, strings, cx))
    }

    /// Has core try again what failed.
    fn retry(&self, cx: &Context<Self>) -> WindowAction {
        let view = cx.weak_entity();
        Rc::new(move |_, cx| {
            // The section of a pressed button is on the page.
            view.update_unless_released(cx, |view, cx| {
                let write = view.calls.keeping.clone().retry_serving();
                view.parts.send("Try again to serve the library", write, cx);
            });
        })
    }
}

impl<K: LibraryKeeping> Render for GpuiKeptHere<K> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let row = |row: GpuiRow| BoxRow::Row(Box::new(row));
        let rows = vec![
            row(self.network_row(window, cx)),
            row(self.port_row(window, cx)),
            row(self.address_row(cx)),
        ];
        let notices = self.notices(theme, window, cx);
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Core, "ui.gpui.settings.kept_here.title").into_owned();
        let note = text!(strings, Core, "ui.gpui.settings.kept_here.while_awake").into_owned();
        let content = GpuiBox { rows, empty: None }.element(theme, strings, window, cx);
        let footer = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .children(notices)
            .child(GpuiNote(note.into()).element(theme, cx));
        GpuiSection {
            eyebrow: None,
            title: Some(title.into()),
            content: content.into_any_element(),
            footer: Some(footer.into_any_element()),
        }
        .element(theme, cx)
    }
}

/// The notice that bae listens for no device, with what was said of it under *Details*, and
/// *Retry* where trying again can help.
pub(crate) fn cannot_listen(
    parts: &SettingsPaneParts,
    detail: &str,
    retry: Option<WindowAction>,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    const ID: &str = "sync-kept-here-cannot-listen";
    let retry_focus = kept_focus((ElementId::from(ID), "retry-focus"), window, cx);
    let details_focus = kept_focus((ElementId::from(ID), "details-focus"), window, cx);
    let strings = parts.strings.read(cx);
    let title =
        text!(strings, Localizable, "bae could not start listening for devices").into_owned();
    let error =
        DisplayError { detail: Some(detail.to_owned()), ..DisplayError::new(title.clone()) };
    FailureNotice {
        id: ID,
        title: Some(title.into()),
        error: &error,
        look: NoticeLook::Filled(Default::default()),
        retry: retry.map(|retry| (retry, &retry_focus)),
        details_focus,
    }
    .element(parts.presentations.downgrade(), &parts.strings, theme, cx)
}

/// The network's line in a menu: its name with its address, or that it is not connected.
pub(crate) fn network_title(
    network: &BridgeNetworkChoice,
    name: &str,
    strings: &Strings,
) -> String {
    match &network.address {
        Some(address) => FactList::joined([Some(name), Some(address.as_str())], strings),
        None => text!(strings, Localizable, "%@ · not connected", name).into_owned(),
    }
}

/// What the address field shows of what core has stored.
fn external(kept: &BridgeKeptHere) -> String {
    kept.external.clone().unwrap_or_default()
}

fn problem(line: String, tone: StatusTone) -> RowText {
    RowText { text: line.into(), tone: Some(tone) }
}

fn buttons_below() -> NoticeLook {
    NoticeLook::Filled(NoticeRow { buttons: NoticeButtons::Below, dismiss: None })
}
