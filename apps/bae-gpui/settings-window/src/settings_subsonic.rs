//! The Subsonic pane: whether Subsonic apps can connect to bae, on which network and port, with
//! what sign-in, and what the server is doing.

use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{FactList, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::GpuiTheme,
    BridgeConfig, BridgeError, BridgeNetworkChoice, BridgeSubsonicNetwork,
    BridgeSubsonicNotRunning, BridgeSubsonicStatus, HeldWhileWriting,
};
use bae_gpui_bae_kit_views::{
    control::Control, pop_up_entries, GpuiPopUpButton, GpuiRow, GpuiSection, PopUpChoose,
    PopUpEntry, PopUpOption, RowText, WindowAction,
};
use bae_gpui_components::{
    BoxRow, CommittedTextField, GpuiBox, GpuiNested, GpuiNote, GpuiPortField, GpuiServedAddresses,
    NestedPart, ServedAddress,
};
use bae_gpui_form_fields::{EditorOptions, InputKind, TextEditor};
use bae_gpui_services::{
    network_names::{NetworkNames, ReadNetworkNames},
    subsonic_server::SubsonicServer,
    subsonic_store::SubsonicStore,
};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Pixels, Render, SharedString, Styled, Subscription, Task, Window,
};

use crate::{
    pane_column::pane_column,
    setting_toggle_row::SettingToggleRow,
    setting_write::{held_or, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
    start_failed_notice::StartFailedNotice,
};

/// The username and password fields' width, as the board draws them.
const CREDENTIAL_FIELD_WIDTH: Pixels = px(180.);

/// What stands for a saved password, which bae does not read back.
const SAVED_PASSWORD: &str = "••••••••";

pub(crate) struct GpuiSettingsSubsonic<S: SubsonicServer> {
    parts: SettingsPaneParts,
    calls: Arc<S>,
    store: Entity<SubsonicStore>,
    read_names: ReadNetworkNames,
    /// The names of the networks in `named`, once their read has answered.
    names: NetworkNames,
    /// The networks whose names were last asked for.
    named: Vec<BridgeNetworkChoice>,
    /// The latest read of the names, which replaces an earlier one.
    names_read: Task<()>,
    port: Entity<CommittedTextField>,
    username: Entity<CommittedTextField>,
    password: Entity<CommittedTextField>,
    /// The switch's value while its write has not returned.
    held_enabled: Option<HeldWhileWriting<bool>>,
    /// The chosen network while its write has not returned.
    held_network: Option<HeldWhileWriting<BridgeSubsonicNetwork>>,
    switch_focus: FocusHandle,
    network_focus: FocusHandle,
    _subscriptions: [Subscription; 4],
}

impl<S: SubsonicServer> GpuiSettingsSubsonic<S> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        calls: Arc<S>,
        store: Entity<SubsonicStore>,
        read_names: ReadNetworkNames,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let config = parts.config.read(cx).subsonic.clone();
        let port = {
            let (parts_, calls) = (parts.clone(), calls.clone());
            GpuiPortField::stored(
                "settings-subsonic-port",
                config.port.to_string(),
                parts.theme.clone(),
                &parts.strings,
                move |text, _, cx| {
                    // The field takes digits alone, so only an empty one has no number. Core
                    // answers that 0 is out of range.
                    let port = if text.is_empty() {
                        0
                    } else {
                        text.parse().expect("a port field takes up to five digits")
                    };
                    let write = calls.clone().set_port(port);
                    send(&parts_, "Save the Subsonic port", write, cx)
                },
                window,
                cx,
            )
        };
        let username = {
            let (parts_, calls) = (parts.clone(), calls.clone());
            let options = field_options("settings-subsonic-username", InputKind::Text);
            let theme = parts.theme.clone();
            cx.new(|cx| {
                let save = move |text, _: &mut Window, cx: &mut App| {
                    let write = calls.clone().set_username(text);
                    send(&parts_, "Save the Subsonic username", write, cx)
                };
                CommittedTextField::new(options, config.username.clone(), theme, save, window, cx)
            })
        };
        let password = {
            let (parts_, calls) = (parts.clone(), calls.clone());
            let options = field_options("settings-subsonic-password", InputKind::Secret);
            let theme = parts.theme.clone();
            let pane = cx.weak_entity();
            cx.new(|cx| {
                let save = move |text: String, window: &mut Window, cx: &mut App| {
                    // An emptied field keeps the saved password, which it never showed.
                    if text.is_empty() {
                        return Task::ready(());
                    }
                    let write = calls.clone().set_password(text.clone());
                    let pane = pane.clone();
                    let mut app = window.to_async(cx);
                    let write = async move {
                        write.await?;
                        // A closed pane took the field and its text with it.
                        drop(pane.update_in(&mut app, |pane, window, cx| {
                            pane.password
                                .update(cx, |field, cx| field.empty_if_still(&text, window, cx))
                        }));
                        Ok(())
                    };
                    send(&parts_, "Save the Subsonic password", write, cx)
                };
                let mut field =
                    CommittedTextField::new(options, String::new(), theme, save, window, cx);
                field.save_only_when_finished();
                field.editor().update(cx, |editor, _| editor.set_empty_mark());
                field
            })
        };
        let subscriptions = [
            cx.observe_in(&parts.strings, window, |pane, _, _, cx| pane.show_server(cx)),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe_in(&parts.config, window, Self::take_stored),
            cx.observe(&store, |pane, _, cx| pane.show_server(cx)),
        ];
        let mut pane = Self {
            parts,
            calls,
            store,
            read_names,
            names: NetworkNames::default(),
            named: Vec::new(),
            names_read: Task::ready(()),
            port,
            username,
            password,
            held_enabled: None,
            held_network: None,
            switch_focus: cx.focus_handle(),
            network_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        };
        pane.show_server(cx);
        pane
    }

    /// Gives the fields what the person has newly stored, and draws the rest of it.
    fn take_stored(
        &mut self,
        config: Entity<BridgeConfig>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let config = config.read(cx).subsonic.clone();
        self.port.update(cx, |field, cx| field.update_stored(config.port.to_string(), window, cx));
        self.username.update(cx, |field, cx| field.update_stored(config.username, window, cx));
        cx.notify();
    }

    /// Marks the fields that stand in the server's way, names them in the app's language, and
    /// reads the names of networks that changed.
    fn show_server(&mut self, cx: &mut Context<Self>) {
        let view = self.store.read(cx).view();
        let causes = causes(&view.status);
        let port_wrong = port_problem(causes).is_some();
        let username_missing = causes.contains(&BridgeSubsonicNotRunning::MissingUsername);
        let password_missing = causes.contains(&BridgeSubsonicNotRunning::MissingPassword);
        let password_saved = view.password_saved;
        let networks = view.networks.clone();
        let strings = self.parts.strings.read(cx);
        let username_label: SharedString =
            text!(strings, Localizable, "Username").into_owned().into();
        let password_label: SharedString =
            text!(strings, Localizable, "Password").into_owned().into();
        let password_hint = if password_saved {
            SharedString::from(SAVED_PASSWORD)
        } else {
            SharedString::default()
        };
        let port = self.port.read(cx).editor().clone();
        port.update(cx, |editor, cx| editor.set_invalid(port_wrong, cx));
        let username = self.username.read(cx).editor().clone();
        username.update(cx, |editor, cx| {
            show_field(editor, username_label, SharedString::default(), username_missing, cx)
        });
        let password = self.password.read(cx).editor().clone();
        password.update(cx, |editor, cx| {
            show_field(editor, password_label, password_hint, password_missing, cx)
        });
        self.read_names(networks, cx);
        cx.notify();
    }

    /// Reads the names of `networks`, unless they were already asked for.
    fn read_names(&mut self, networks: Vec<BridgeNetworkChoice>, cx: &mut Context<Self>) {
        if self.named == networks {
            return;
        }
        let interfaces = networks.iter().map(|network| network.interface.clone()).collect();
        self.named = networks;
        let read = (self.read_names)(interfaces, cx);
        self.names_read = cx.spawn(async move |pane, cx| {
            let names = read.await;
            // The pane keeps this task, so it is open while the task runs.
            drop(pane.update(cx, |pane, cx| {
                pane.names = names;
                cx.notify();
            }));
        });
    }

    fn choose_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.held_enabled,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).subsonic.enabled,
        };
        let write = self.calls.clone().set_enabled(enabled);
        self.write(setting, enabled, "Turn the Subsonic server on or off", write, cx);
    }

    fn choose_network(&mut self, network: BridgeSubsonicNetwork, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.held_network,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).subsonic.network.clone(),
        };
        let write = self.calls.clone().set_network(network.clone());
        self.write(setting, network, "Save the Subsonic server's network", write, cx);
    }

    fn write<V: Clone + PartialEq + 'static>(
        &mut self,
        setting: SettingWrite<Self, V>,
        chosen: V,
        operation: &'static str,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        cx: &mut Context<Self>,
    ) {
        let report = self.parts.report.clone();
        let sent = self.parts.command();
        setting.send(self, chosen, sent, write, move |error, cx| report(operation, error, cx), cx);
    }

    fn switch_row(&self, cx: &mut Context<Self>) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let label = text!(strings, Localizable, "Subsonic server").into_owned();
        let note = self.server_note(strings, cx);
        let pane = cx.weak_entity();
        SettingToggleRow {
            control: Control::new("settings-subsonic-enabled", label, &self.switch_focus),
            note: Some(note),
            info: None,
            on: held_or(&self.held_enabled, self.parts.config.read(cx).subsonic.enabled),
        }
        .row(
            move |enabled, _, cx| {
                // The pane of a turned switch is open.
                drop(pane.update(cx, |pane, cx| pane.choose_enabled(enabled, cx)));
            },
            direction,
            self.parts.theme.read(cx).theme(),
            cx,
        )
    }

    /// What the server does, under the switch. A reason that one field can fix shows at that
    /// field instead.
    fn server_note(&self, strings: &Strings, cx: &App) -> SharedString {
        let note = match &self.store.read(cx).view().status {
            BridgeSubsonicStatus::Off => {
                text!(strings, Localizable, "Stream your library using a Subsonic app")
            }
            BridgeSubsonicStatus::Running { .. } => text!(strings, Localizable, "Running"),
            BridgeSubsonicStatus::NotRunning { causes, .. } => {
                let gone = causes.iter().find_map(|cause| match cause {
                    BridgeSubsonicNotRunning::NetworkGone { interface } => Some(interface),
                    _ => None,
                });
                match gone {
                    Some(interface) => {
                        let name = self.names.name(interface);
                        text!(strings, Localizable, "Not running: %@ is not connected", name)
                    }
                    None => text!(strings, Localizable, "Not running"),
                }
            }
        };
        note.into_owned().into()
    }

    /// The notice of a server that could not start for a reason of its own.
    fn start_failed(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<BoxRow> {
        let detail =
            causes(&self.store.read(cx).view().status).iter().find_map(|cause| match cause {
                BridgeSubsonicNotRunning::Failed { detail } => Some(detail.clone()),
                _ => None,
            })?;
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Core, "ui.gpui.settings.servers.start_failed").into_owned();
        let advice =
            text!(strings, Core, "ui.gpui.settings.subsonic.start_failed_advice").into_owned();
        let pane = cx.weak_entity();
        let retry: WindowAction = Rc::new(move |_, cx| {
            // The pane of a pressed button is open. Turning a server that is on sends it the
            // saved settings again.
            drop(pane.update(cx, |pane, cx| pane.choose_enabled(true, cx)));
        });
        let notice = StartFailedNotice {
            id: "settings-subsonic-start-failed",
            title: title.into(),
            advice: advice.into(),
            detail,
            retry,
        }
        .element(&self.parts.presentations, &self.parts.strings, theme, window, cx);
        Some(BoxRow::Nested(GpuiNested { parts: vec![NestedPart::Content(notice)] }))
    }

    /// The *Available on* row: where the server listens, and where apps connect while it runs.
    fn network_row(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiRow {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Available on").into_owned();
        let mut row = GpuiRow::new(title.clone());
        if let BridgeSubsonicStatus::Running { addresses } = &self.store.read(cx).view().status {
            let addresses: Vec<ServedAddress> = addresses
                .iter()
                .map(|address| ServedAddress {
                    url: address.url.clone().into(),
                    network: address
                        .interface
                        .as_deref()
                        .map(|interface| self.names.name(interface).to_owned().into()),
                })
                .collect();
            if !addresses.is_empty() {
                let addresses = GpuiServedAddresses(addresses);
                row.note_view = Some(addresses.element(theme, &self.parts.strings, window, cx));
            }
        }
        row.controls.push(self.network_pop_up(title, theme, cx));
        row
    }

    fn network_pop_up(
        &self,
        title: String,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.parts.strings.read(cx);
        let this_computer: SharedString =
            text!(strings, Core, "ui.gpui.settings.subsonic.this_computer_only")
                .into_owned()
                .into();
        let every: SharedString = text!(strings, Localizable, "Every network").into_owned().into();
        let chosen =
            held_or(&self.held_network, self.parts.config.read(cx).subsonic.network.clone());
        let closed = match &chosen {
            BridgeSubsonicNetwork::ThisMachine => this_computer.clone(),
            BridgeSubsonicNetwork::Interface { interface } => {
                self.names.name(interface).to_owned().into()
            }
            BridgeSubsonicNetwork::Every => every.clone(),
        };
        let networks: Vec<(BridgeSubsonicNetwork, SharedString)> = self
            .store
            .read(cx)
            .view()
            .networks
            .iter()
            .map(|network| {
                let name = self.names.name(&network.interface);
                let title = match &network.address {
                    Some(address) => {
                        FactList::joined([Some(name), Some(address.as_str())], strings)
                    }
                    None => text!(strings, Localizable, "%@ · not connected", name).into_owned(),
                };
                let interface = network.interface.clone();
                (BridgeSubsonicNetwork::Interface { interface }, title.into())
            })
            .collect();
        let choose: PopUpChoose<BridgeSubsonicNetwork> =
            Rc::new(cx.listener(|pane, network: &BridgeSubsonicNetwork, _, cx| {
                pane.choose_network(network.clone(), cx)
            }));
        GpuiPopUpButton {
            control: Control::new("settings-subsonic-network", title, &self.network_focus),
            value: closed,
            entries: Rc::new(move |_| {
                let option = |value: BridgeSubsonicNetwork, title: SharedString| {
                    PopUpEntry::Option(PopUpOption { title, value, detail: None })
                };
                let mut entries =
                    vec![option(BridgeSubsonicNetwork::ThisMachine, this_computer.clone())];
                if !networks.is_empty() {
                    entries.push(PopUpEntry::Divider);
                    entries.extend(
                        networks.iter().map(|(value, title)| option(value.clone(), title.clone())),
                    );
                }
                entries.push(PopUpEntry::Divider);
                entries.push(option(BridgeSubsonicNetwork::Every, every.clone()));
                pop_up_entries(entries, &chosen, choose.clone())
            }),
            native: false,
            width: None,
            stack: self.parts.presentations.clone(),
            theme,
        }
        .into_any_element()
    }

    fn port_row(&self, window: &Window, cx: &App) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let mut row = GpuiRow::new(text!(strings, Localizable, "Port").into_owned());
        row.note = port_problem(causes(&self.store.read(cx).view().status)).map(|problem| {
            let line = match problem {
                PortProblem::Taken => {
                    text!(strings, Localizable, "Another app is using this port")
                }
                PortProblem::OutOfRange => {
                    text!(strings, Localizable, "Use a number from 1 to 65535")
                }
            };
            danger(line.into_owned())
        });
        row.controls.push(GpuiPortField::element(self.port.clone(), window).into_any_element());
        row
    }

    /// The username's or the password's row, which says so under `title` while the server can't
    /// start without it.
    fn sign_in_row(
        &self,
        title: SharedString,
        field: &Entity<CommittedTextField>,
        missing: BridgeSubsonicNotRunning,
        cx: &App,
    ) -> BoxRow {
        let strings = self.parts.strings.read(cx);
        let mut row = GpuiRow::new(title);
        if causes(&self.store.read(cx).view().status).contains(&missing) {
            let line = text!(strings, Localizable, "Required to start the server");
            row.note = Some(danger(line.into_owned()));
        }
        row.controls.push(div().w(CREDENTIAL_FIELD_WIDTH).child(field.clone()).into_any_element());
        BoxRow::Row(Box::new(row))
    }
}

impl<S: SubsonicServer> Render for GpuiSettingsSubsonic<S> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let mut server = vec![BoxRow::Row(Box::new(self.switch_row(cx)))];
        server.extend(self.start_failed(window, cx));
        server.push(BoxRow::Row(Box::new(self.network_row(window, cx))));
        server.push(BoxRow::Row(Box::new(self.port_row(window, cx))));
        let strings = self.parts.strings.read(cx);
        let title = |line: std::borrow::Cow<'_, str>| SharedString::from(line.into_owned());
        let sign_in = vec![
            self.sign_in_row(
                title(text!(strings, Localizable, "Username")),
                &self.username,
                BridgeSubsonicNotRunning::MissingUsername,
                cx,
            ),
            self.sign_in_row(
                title(text!(strings, Localizable, "Password")),
                &self.password,
                BridgeSubsonicNotRunning::MissingPassword,
                cx,
            ),
        ];
        let sign_in_title = title(text!(strings, Localizable, "Sign-in"));
        let note = title(text!(strings, Core, "ui.gpui.settings.subsonic.password_note"));
        let server = GpuiBox { rows: server, empty: None }.element(theme, strings, window, cx);
        let sign_in = GpuiBox { rows: sign_in, empty: None }.element(theme, strings, window, cx);
        let footer = GpuiNote(note).element(theme, cx).into_any_element();
        let sections = vec![
            GpuiSection {
                eyebrow: None,
                title: None,
                content: server.into_any_element(),
                footer: None,
            },
            GpuiSection {
                eyebrow: None,
                title: Some(sign_in_title),
                content: sign_in.into_any_element(),
                footer: Some(footer),
            },
        ];
        pane_column("settings-pane-subsonic", sections, theme, cx)
    }
}

/// Sends a field's `write`, and says in the window's alert when it fails, also after the pane has
/// closed.
fn send(
    parts: &SettingsPaneParts,
    operation: &'static str,
    write: impl Future<Output = Result<(), BridgeError>> + 'static,
    cx: &mut App,
) -> Task<()> {
    let mut sent = parts.command();
    let report = parts.report.clone();
    cx.spawn(async move |cx| {
        if let Err(error) = sent.run(write).await {
            cx.update(|cx| report(operation, &error, cx));
        }
    })
}

/// A sign-in field's editor, which takes its words as the pane shows the server.
fn field_options(id: &'static str, input: InputKind) -> EditorOptions {
    EditorOptions {
        id: id.into(),
        label: SharedString::default(),
        placeholder: SharedString::default(),
        input,
    }
}

fn show_field(
    editor: &mut TextEditor,
    label: SharedString,
    hint: SharedString,
    invalid: bool,
    cx: &mut Context<TextEditor>,
) {
    editor.set_words(label, hint, cx);
    editor.set_invalid(invalid, cx);
}

/// Why the server isn't running; nothing while it is off or runs.
fn causes(status: &BridgeSubsonicStatus) -> &[BridgeSubsonicNotRunning] {
    match status {
        BridgeSubsonicStatus::NotRunning { causes, .. } => causes,
        BridgeSubsonicStatus::Off | BridgeSubsonicStatus::Running { .. } => &[],
    }
}

/// What is wrong with the port.
#[derive(Clone, Copy)]
enum PortProblem {
    Taken,
    OutOfRange,
}

fn port_problem(causes: &[BridgeSubsonicNotRunning]) -> Option<PortProblem> {
    causes.iter().find_map(|cause| match cause {
        BridgeSubsonicNotRunning::PortTaken => Some(PortProblem::Taken),
        BridgeSubsonicNotRunning::PortOutOfRange => Some(PortProblem::OutOfRange),
        _ => None,
    })
}

fn danger(line: String) -> RowText {
    RowText { text: line.into(), tone: Some(StatusTone::Danger) }
}
