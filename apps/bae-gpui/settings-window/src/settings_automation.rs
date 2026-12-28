//! The Automation pane: whether agents can connect to bae, on which port, what
//! the MCP server is doing and the token they use.

use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::error_failed_call,
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeError, BridgeServerError, BridgeServerStatus, HeldWhileWriting,
};
use bae_gpui_bae_kit::{diagnostics::BugReports, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_services::{SectionLoad, SettingsRead};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, shot_elements::shown_text,
    view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    FailedReadNotice, FailureNotice, GpuiButton, GpuiRow, GpuiSection, NoticeLook, Pasteboard,
    WindowAction,
};
use bae_gpui_components::{BoxRow, GpuiBox, GpuiPortField, SelectableText};
use bae_gpui_form_fields::{EditorEvent, TextEditor};
use bae_gpui_services::automation::Automation;
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window, WindowId,
};

use crate::{
    pane_column::pane_column, setting_toggle_row::SettingToggleRow, setting_write::held_or,
    settings_pane_parts::SettingsPaneParts, start_failed_notice::StartFailedNotice,
};

/// What the line under the status says after a token button worked.
#[derive(Clone, Copy)]
enum TokenAction {
    Copy,
    Rotate,
}

/// What a save or a token button left under the status.
enum Message {
    Done(TokenAction),
    Failed(DisplayError),
}

/// What a failed command is logged as, and how its line starts.
#[derive(Clone, Copy)]
enum Command {
    Save,
    Token(TokenAction),
}

impl Command {
    fn operation(self) -> &'static str {
        match self {
            Self::Save => "Save the MCP server's settings",
            Self::Token(TokenAction::Copy) => "Copy the MCP token",
            Self::Token(TokenAction::Rotate) => "Rotate the MCP token",
        }
    }

    fn line(self, cause: &str, strings: &Strings) -> String {
        match self {
            Self::Save => text!(strings, Localizable, "Could not update MCP settings: %@", cause),
            Self::Token(TokenAction::Copy) => {
                text!(strings, Localizable, "Could not copy MCP token: %@", cause)
            }
            Self::Token(TokenAction::Rotate) => {
                text!(strings, Localizable, "Could not rotate MCP token: %@", cause)
            }
        }
        .into_owned()
    }
}

pub(crate) struct GpuiSettingsAutomation<A: Automation> {
    parts: SettingsPaneParts,
    calls: Arc<A>,
    /// The server's status, read while the pane shows.
    status: Entity<SettingsRead<BridgeServerStatus>>,
    /// The typed port, which *Save* and the switch send.
    port: Entity<TextEditor>,
    /// The stored port that the field last took.
    stored_port: u16,
    /// The switch's value while a save has not returned.
    held_enabled: Option<HeldWhileWriting<bool>>,
    /// Whether a token button's call runs.
    token_running: bool,
    message: Option<Message>,
    switch_focus: FocusHandle,
    save_focus: FocusHandle,
    copy_focus: FocusHandle,
    rotate_focus: FocusHandle,
    _subscriptions: [Subscription; 5],
}

impl<A: Automation> GpuiSettingsAutomation<A> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        calls: Arc<A>,
        reporter: BugReports,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let status = cx.new(|_| {
            SettingsRead::new(parts.unanswered(), reporter, |error| {
                error_failed_call("Read the MCP server's status", &error)
            })
        });
        let subscribed = calls.clone();
        status.update(cx, |status, cx| status.start(move || subscribed.mcp_server_status(), cx));
        let stored_port = parts.config.read(cx).mcp.port;
        let port = GpuiPortField::draft(
            "settings-mcp-port",
            stored_port.to_string(),
            parts.theme.clone(),
            &parts.strings,
            window,
            cx,
        );
        port.update(cx, |port, _| port.set_submit_handler());
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe_in(&parts.config, window, Self::take_stored_port),
            cx.observe(&status, |_, _, cx| cx.notify()),
            cx.subscribe_in(&port, window, |pane, _, event, window, cx| {
                if matches!(event, EditorEvent::Submitted) {
                    pane.save_shown(window, cx);
                }
            }),
        ];
        Self {
            parts,
            calls,
            status,
            port,
            stored_port,
            held_enabled: None,
            token_running: false,
            message: None,
            switch_focus: cx.focus_handle(),
            save_focus: cx.focus_handle(),
            copy_focus: cx.focus_handle(),
            rotate_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// Puts a newly stored port in the field, over what was typed there.
    fn take_stored_port(
        &mut self,
        config: Entity<bae_gpui_bae_kit::BridgeConfig>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let port = config.read(cx).mcp.port;
        if port != self.stored_port {
            self.stored_port = port;
            self.port.update(cx, |field, cx| field.set_text(port.to_string(), window, cx));
        }
        cx.notify();
    }

    fn shown_enabled(&self, cx: &App) -> bool {
        held_or(&self.held_enabled, self.parts.config.read(cx).mcp.enabled)
    }

    /// Whether the buttons are off: a save or a token call runs.
    fn working(&self) -> bool {
        self.held_enabled.is_some() || self.token_running
    }

    /// Saves the switch as it shows with the typed port.
    fn save_shown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let enabled = self.shown_enabled(cx);
        self.save_typed(enabled, window, cx);
    }

    /// Saves `enabled` with the typed port, or says why the port can't be saved.
    fn save_typed(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        match self.port.read(cx).text().parse::<u16>() {
            Ok(port) if port > 0 => {
                // The field shows the number that the save writes.
                self.port.update(cx, |field, cx| field.set_text(port.to_string(), window, cx));
                self.save(enabled, port, window, cx)
            }
            _ => {
                let strings = self.parts.strings.read(cx);
                let cause = text!(strings, Localizable, "Enter a port from 1 to 65535.");
                let line = Command::Save.line(&cause, strings);
                self.message = Some(Message::Failed(DisplayError::new(line)));
                cx.notify();
            }
        }
    }

    /// Writes the server's settings. A save that a later one replaced still
    /// runs, and still reports its failure, also after the pane has closed.
    fn save(&mut self, enabled: bool, port: u16, window: &mut Window, cx: &mut Context<Self>) {
        HeldWhileWriting::start(&mut self.held_enabled, enabled);
        let write = self.calls.clone().set_mcp_server_config(enabled, port);
        self.run(Command::Save, write, window, cx, |pane, saved| {
            HeldWhileWriting::end(&mut pane.held_enabled);
            saved.map(|()| None)
        });
    }

    fn copy_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = self.calls.clone().get_mcp_token();
        self.run_token(TokenAction::Copy, read, window, cx);
    }

    fn rotate_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let token = self.calls.generate_mcp_token();
        let store = self.calls.clone().set_mcp_token(token.clone());
        let rotate = async move { store.await.map(|()| token) };
        self.run_token(TokenAction::Rotate, rotate, window, cx);
    }

    /// Copies the token that `answer` gives, also after the pane has closed.
    fn run_token(
        &mut self,
        action: TokenAction,
        answer: impl Future<Output = Result<String, BridgeError>> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.token_running = true;
        let answer = {
            let app = cx.to_async();
            async move { answer.await.inspect(|token| app.update(|cx| Pasteboard::copy(token, cx))) }
        };
        self.run(Command::Token(action), answer, window, cx, move |pane, answered| {
            pane.token_running = false;
            answered.map(|_| Some(Message::Done(action)))
        });
    }

    /// Sends one command, counted until it ends. `answered` turns its answer
    /// into what the pane says under the status. A failure that arrives after
    /// the pane closed shows in the window's alert.
    fn run<T: 'static>(
        &mut self,
        command: Command,
        answer: impl Future<Output = Result<T, BridgeError>> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
        answered: impl FnOnce(&mut Self, Result<T, BridgeError>) -> Result<Option<Message>, BridgeError>
            + 'static,
    ) {
        self.message = None;
        let mut sent = self.parts.command();
        let parts = self.parts.clone();
        let window = window.window_handle().window_id();
        cx.spawn(async move |pane, cx| {
            let answer = sent.run(answer).await;
            let failed = answer.as_ref().err().cloned();
            let pane_open = pane
                .update(cx, |pane, cx| {
                    let message = answered(pane, answer).unwrap_or_else(|error| {
                        failure(command, &error, pane.parts.strings.read(cx)).map(Message::Failed)
                    });
                    // A command with nothing to say leaves what another one said.
                    if message.is_some() {
                        pane.message = message;
                    }
                    cx.notify();
                })
                .is_ok();
            if let (false, Some(error)) = (pane_open, failed) {
                cx.update(|cx| alert(command, &error, &parts, window, cx));
            }
            drop(sent);
        })
        .detach();
        cx.notify();
    }

    fn switch_row(&self, cx: &mut Context<Self>) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let label = text!(strings, Localizable, "Enable MCP server").into_owned();
        let pane = cx.weak_entity();
        SettingToggleRow {
            control: Control::new("settings-mcp-enabled", label, &self.switch_focus),
            note: None,
            info: None,
            on: self.shown_enabled(cx),
        }
        .row(
            move |enabled, window, cx| {
                // The pane of a turned switch is open.
                pane.update_unless_released(cx, |pane, cx| pane.save_typed(enabled, window, cx));
            },
            self.parts.theme.read(cx).theme(),
            cx,
        )
    }

    fn port_row(&self, window: &Window, cx: &mut Context<Self>) -> GpuiRow {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let save = text!(strings, Localizable, "Save").into_owned();
        let title = text!(strings, Localizable, "Port").into_owned();
        let pane = cx.weak_entity();
        let save =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("settings-mcp-save", save, &self.save_focus)
                        .enabled(!self.working()),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // The pane of a pressed button is open.
                        pane.update_unless_released(cx, |pane, cx| pane.save_shown(window, cx));
                    },
                    cx,
                );
        let field = div()
            .flex()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .child(GpuiPortField::element(self.port.clone(), window))
            .child(save);
        let mut row = GpuiRow::new(title);
        row.controls.push(field.into_any_element());
        row
    }

    fn status_row(&self, cx: &App) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let mut row = GpuiRow::new(text!(strings, Localizable, "Status").into_owned());
        match self.status.read(cx).value() {
            Some(BridgeServerStatus::Disabled) => {
                row.value = Some(text!(strings, Localizable, "Disabled").into_owned().into());
            }
            Some(BridgeServerStatus::Running { url }) => row.controls.push(
                SelectableText {
                    id: "settings-mcp-address".into(),
                    text: url.clone().into(),
                    cut: None,
                    single_line: true,
                    theme: self.parts.theme.read(cx).theme(),
                }
                .into_any_element(),
            ),
            Some(BridgeServerStatus::Error { .. }) => {
                row.value = Some(text!(strings, Localizable, "Not running").into_owned().into());
            }
            None => {}
        }
        row
    }

    /// Why the server isn't running, or why its status couldn't be read.
    fn status_notice(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pane = cx.weak_entity();
        let theme = self.parts.theme.read(cx).theme();
        match self.status.read(cx).state() {
            SectionLoad::Loaded(BridgeServerStatus::Error { error }) => {
                let strings = self.parts.strings.read(cx);
                let title: SharedString = server_error_title(error, strings).into();
                let advice =
                    text!(strings, Core, "ui.gpui.settings.automation.start_failed_advice")
                        .into_owned()
                        .into();
                let detail = server_error_detail(error).to_owned();
                let retry: WindowAction = Rc::new(move |window, cx| {
                    // The pane of a pressed button is open.
                    pane.update_unless_released(cx, |pane, cx| {
                        let config = pane.parts.config.read(cx).mcp.clone();
                        pane.save(config.enabled, config.port, window, cx)
                    });
                });
                let notice = StartFailedNotice {
                    id: "settings-mcp-start-failed",
                    title,
                    advice,
                    detail,
                    retry,
                };
                Some(notice.element(
                    &self.parts.presentations,
                    &self.parts.strings,
                    theme,
                    window,
                    cx,
                ))
            }
            SectionLoad::Failed(error) => {
                let error = error.display_error(self.parts.strings.read(cx))?;
                let status = self.status.downgrade();
                let retry: WindowAction = Rc::new(move |_, cx| {
                    // The status is read while its pane shows.
                    status.update_unless_released(cx, |status, cx| status.retry(cx));
                });
                let notice = FailedReadNotice { id: "settings-mcp-status-failed", error, retry };
                Some(notice.element(
                    &self.parts.presentations,
                    &self.parts.strings,
                    theme,
                    window,
                    cx,
                ))
            }
            SectionLoad::Loading | SectionLoad::Loaded(_) => None,
        }
    }

    fn message_row(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<BoxRow> {
        let theme = self.parts.theme.read(cx).theme();
        match self.message.as_ref()? {
            Message::Done(action) => {
                let strings = self.parts.strings.read(cx);
                let line = match action {
                    TokenAction::Copy => text!(strings, Localizable, "Token copied"),
                    TokenAction::Rotate => {
                        text!(strings, Localizable, "Token rotated and copied")
                    }
                };
                let line: SharedString = line.into_owned().into();
                let line = GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .px(ThemeSpace::GROUP)
                    .py(ThemeSpace::FIELD_INSET)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(line, cx));
                Some(BoxRow::Control(line.into_any_element()))
            }
            Message::Failed(error) => {
                let id = "settings-mcp-failed";
                let notice = FailureNotice {
                    id,
                    title: None,
                    error,
                    look: NoticeLook::Filled(Default::default()),
                    retry: None,
                    details_focus: kept_focus(id, window, cx),
                }
                .element(
                    self.parts.presentations.downgrade(),
                    &self.parts.strings,
                    theme,
                    cx,
                );
                Some(BoxRow::Notice(notice))
            }
        }
    }

    fn token_buttons(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let working = self.working();
        let copy = text!(strings, Localizable, "Copy token").into_owned();
        let rotate = text!(strings, Localizable, "Rotate token").into_owned();
        let pane = cx.weak_entity();
        let copy =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("settings-mcp-copy-token", copy, &self.copy_focus)
                        .enabled(!working),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // The pane of a pressed button is open.
                        pane.update_unless_released(cx, |pane, cx| pane.copy_token(window, cx));
                    },
                    cx,
                );
        let pane = cx.weak_entity();
        let rotate =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("settings-mcp-rotate-token", rotate, &self.rotate_focus)
                        .enabled(!working),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // The pane of a pressed button is open.
                        pane.update_unless_released(cx, |pane, cx| pane.rotate_token(window, cx));
                    },
                    cx,
                );
        div()
            .flex()
            .gap(ThemeSpace::RELATED)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::FIELD_INSET)
            .child(copy)
            .child(rotate)
            .into_any_element()
    }
}

impl<A: Automation> Render for GpuiSettingsAutomation<A> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let mut server = vec![
            BoxRow::Row(Box::new(self.switch_row(cx))),
            BoxRow::Row(Box::new(self.port_row(window, cx))),
            BoxRow::Row(Box::new(self.status_row(cx))),
        ];
        server.extend(self.status_notice(window, cx).map(BoxRow::Notice));
        server.extend(self.message_row(window, cx));
        let tokens = vec![BoxRow::Control(self.token_buttons(cx))];
        let sections = [server, tokens].map(|rows| {
            let strings = self.parts.strings.read(cx);
            let content = GpuiBox { rows, empty: None }.element(theme, strings, window, cx);
            GpuiSection {
                eyebrow: None,
                title: None,
                content: content.into_any_element(),
                footer: None,
            }
        });
        pane_column("settings-pane-automation", sections.into(), theme, cx)
    }
}

/// The line of a failed command, or none for a failure that says nothing, such
/// as a cancellation.
fn failure(command: Command, error: &BridgeError, strings: &Strings) -> Option<DisplayError> {
    error_failed_call(command.operation(), error);
    let shown = error.display_error(strings)?;
    Some(DisplayError { line: command.line(&shown.line, strings), ..shown })
}

/// Shows a failure whose pane has closed in the alert of the pane's window.
fn alert(
    command: Command,
    error: &BridgeError,
    parts: &SettingsPaneParts,
    window: WindowId,
    cx: &mut App,
) {
    let Some(shown) = failure(command, error, parts.strings.read(cx)) else { return };
    parts.ui.update(cx, |ui, cx| ui.show_error(window, shown, None, cx));
}

/// The title of the notice of a server that isn't running because of `error`.
fn server_error_title(error: &BridgeServerError, strings: &Strings) -> String {
    match error {
        BridgeServerError::PortInUse { .. } | BridgeServerError::BindFailed { .. } => {
            text!(strings, Core, "ui.gpui.settings.servers.start_failed")
        }
        BridgeServerError::InvalidConfig { .. } => {
            text!(strings, Localizable, "Invalid MCP server configuration")
        }
        BridgeServerError::CredentialUnavailable { .. } => {
            text!(strings, Localizable, "MCP token unavailable")
        }
        BridgeServerError::ServerFailed { .. } => {
            text!(strings, Localizable, "MCP server stopped")
        }
    }
    .into_owned()
}

fn server_error_detail(error: &BridgeServerError) -> &str {
    match error {
        BridgeServerError::InvalidConfig { detail }
        | BridgeServerError::CredentialUnavailable { detail }
        | BridgeServerError::PortInUse { detail }
        | BridgeServerError::BindFailed { detail }
        | BridgeServerError::ServerFailed { detail } => detail,
    }
}
