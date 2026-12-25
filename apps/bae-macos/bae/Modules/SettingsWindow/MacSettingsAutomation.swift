import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import Observation
import SwiftUI
import os.log

private let logger = Logger.bae("MacSettingsAutomation")

struct MacSettingsAutomation: View {
    @CountsBody(MacSettingsAutomation.self)
    private var countsBody

    @Environment(Automation.self)
    var automation
    @Environment(ConfigStore.self)
    var configStore

    private let copyToPasteboard: @MainActor (String) -> Void

    init(copyToPasteboard: @escaping @MainActor (String) -> Void) {
        self.copyToPasteboard = copyToPasteboard
    }

    var body: some View {
        AutomationSettingsContent(
            automation: automation,
            configStore: configStore,
            copyToPasteboard: copyToPasteboard
        )
        .countsLayout(countsBody)
    }
}

// MARK: - AutomationSettingsContent

struct AutomationSettingsContent: View {
    @CountsBody(AutomationSettingsContent.self)
    private var countsBody

    let automation: Automation
    let configStore: ConfigStore
    let copyToPasteboard: @MainActor (String) -> Void

    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    private var uiStore

    /// The toggle's new value while the save that writes it has not
    /// returned, named by that save. The toggle draws the stored value otherwise.
    @State
    private var heldEnabled: HeldToggle?
    @State
    private var switchAction = SwitchAction()
    /// How many saves have started, which names each save.
    @State
    private var saves = 0
    @State
    private var portText: String
    /// The server's status, read while the pane shows. Only the Status row and
    /// the notice under it read it, so a new status redraws those alone.
    @State
    private var statusRead = SettingsRead<BridgeServerStatus>(
        "MCP server status"
    )
    /// The save of the switch and the port, which the next save replaces.
    /// Closing the pane leaves it running.
    @State
    private var configSave = CancellableTaskSlot()
    /// Whether a token button's call runs. Nothing cancels it.
    @State
    private var isActingOnToken = false
    @State
    private var presence = ScreenPresence()
    @State
    private var message: AutomationSettingsMessage?

    private enum TokenAction {
        case copy
        case rotate
    }

    private enum AutomationSettingsMessage {
        case feedback(String)
        case error(DisplayError)
    }

    /// `initialFeedback` is the line a token button left under the status,
    /// which a shot draws without pressing one.
    init(
        automation: Automation,
        configStore: ConfigStore,
        copyToPasteboard: @escaping @MainActor (String) -> Void,
        initialFeedback: String? = nil
    ) {
        self.automation = automation
        self.configStore = configStore
        self.copyToPasteboard = copyToPasteboard
        _portText = State(initialValue: String(configStore.config.mcp.port))
        _message = State(
            initialValue: initialFeedback.map(
                AutomationSettingsMessage.feedback
            )
        )
    }

    private var isWorking: Bool { heldEnabled != nil || isActingOnToken }

    var body: some View {
        SettingsPane(.automation) {
            form
                .tracksPresence(presence)
        }
        .onChange(of: configStore.config.mcp.port) { _, port in
            portText = String(port)
        }
        .readTask { await statusRead.follow(automation.mcpServerStatus) }
        .countsLayout(countsBody)
    }

    private var form: some View {
        Form {
            MacSection {
                MacRow("Enable MCP server") {
                    MacSwitch(
                        "Enable MCP server",
                        isOn: enabled,
                        action: switchAction,
                        set: setEnabled
                    )
                }
                MacFieldRow("Port") {
                    MacPortField(draft: $portText)
                        .onFieldSubmit(applyPort)
                    MacButton("Save", action: applyPort)
                        .disabled(isWorking)
                }
                McpStatusRow(read: statusRead)
                McpStatusNotice(read: statusRead)
                switch message {
                case .feedback(let text):
                    Text(text)
                        .themeText(.body)
                        .foregroundStyle(Theme.textSecondary)
                        .settingsRowAsTallAsContent()
                case .error(let failure):
                    MacNotice(error: failure)
                case nil:
                    EmptyView()
                }
            }
            MacSection {
                HStack(spacing: ThemeSpace.related) {
                    MacButton("Copy token", action: copyToken)
                    MacButton("Rotate token", action: rotateToken)
                }
                .disabled(isWorking)
            }
        }
        .formStyle(.settings)
    }

    private func setEnabled(_ target: Bool) {
        save(enabled: target)
    }

    private func applyPort() {
        save(enabled: enabled)
    }

    /// Write `targetEnabled` and the typed port. The toggle draws
    /// `targetEnabled` until this save returns, then the stored value, which
    /// is the old one when the save failed.
    private func save(enabled targetEnabled: Bool) {
        message = nil
        saves += 1
        let save = saves
        heldEnabled = HeldToggle(value: targetEnabled, save: save)
        let automation = automation
        portText = CommittedTextField.number(writtenBy: portText)
        let portText = portText
        let (presence, uiStore) = (presence, uiStore)
        configSave.replace(counting: commandCount) {
            do {
                defer { releaseHeldEnabled(save: save) }
                try await automation.setMcpServerConfig(
                    targetEnabled,
                    portText
                )
            }
            catch is CancellationError {
                logger.debug("MCP settings update task cancelled")
            }
            catch {
                logger.error(
                    "MCP settings update failed: \(String(reflecting: error))"
                )
                guard !Task.isCancelled else { return }
                guard
                    let failure = DisplayError(error)?
                        .rewording({
                            String(
                                localized:
                                    "Could not update MCP settings: \($0)"
                            )
                        })
                else { return }
                presence.show(failure, orAlertIn: uiStore) {
                    message = .error($0)
                }
            }
        }
    }

    private func copyToken() {
        let automation = automation
        copyTokenFrom(
            action: .copy,
            tokenProvider: { try await automation.getMcpToken() }
        )
    }

    private func rotateToken() {
        let automation = automation
        copyTokenFrom(
            action: .rotate,
            tokenProvider: {
                let token = try await automation.generateMcpToken()
                try await automation.setMcpToken(token)
                return token
            }
        )
    }

    private func copyTokenFrom(
        action: TokenAction,
        tokenProvider: @escaping @Sendable () async throws -> String
    ) {
        message = nil
        isActingOnToken = true
        let (presence, uiStore) = (presence, uiStore)
        UnansweredCommand.task(counting: commandCount) {
            defer { isActingOnToken = false }
            do {
                let token = try await tokenProvider()
                copyToPasteboard(token)
                let feedbackText =
                    switch action {
                    case .copy: String(localized: "Token copied")
                    case .rotate: String(localized: "Token rotated and copied")
                    }
                message = .feedback(feedbackText)
            }
            catch is CancellationError {
                logger.debug("MCP token task cancelled")
            }
            catch {
                logger.error(
                    "MCP token task failed: \(String(reflecting: error))"
                )
                guard let shown = DisplayError(error) else { return }
                let failure =
                    switch action {
                    case .copy:
                        shown.rewording {
                            String(localized: "Could not copy MCP token: \($0)")
                        }
                    case .rotate:
                        shown.rewording {
                            String(
                                localized: "Could not rotate MCP token: \($0)"
                            )
                        }
                    }
                presence.show(failure, orAlertIn: uiStore) {
                    message = .error($0)
                }
            }
        }
    }
}

/// The MCP switch's value while a save writes it, named by that save.
private struct HeldToggle {
    let value: Bool
    let save: Int
}

/// What the MCP switch draws.
extension AutomationSettingsContent {
    /// The value that a save that has not returned yet writes, else the stored
    /// value.
    private var enabled: Bool {
        heldEnabled?.value ?? configStore.config.mcp.enabled
    }

    /// The save `save` returned: the switch draws the stored value, unless a
    /// later save holds its own.
    private func releaseHeldEnabled(save: Int) {
        if heldEnabled?.save == save {
            heldEnabled = nil
        }
    }
}

/// The Status row of Settings' Automation pane: what the MCP server does now.
struct McpStatusRow: View {
    @CountsBody(McpStatusRow.self)
    private var countsBody

    let read: SettingsRead<BridgeServerStatus>

    var body: some View {
        // The row counts its body runs alone, as `MacRow` does, so that the
        // settings box reads the row's placement.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow("Status") {
            switch read.value {
            case .disabled:
                Text("Disabled")
                    .foregroundStyle(Theme.textSecondary)
            case .running(let url):
                Text(url)
                    .textSelection(.enabled)
                    // The address stays whole on its line.
                    .fixedSize()
            case .error:
                Text("Not running")
                    .foregroundStyle(Theme.textSecondary)
            case nil:
                EmptyView()
            }
        }
    }
}

/// The notice under the Status row: why the server isn't running, or why its
/// status couldn't be read. It is no row while there is neither.
struct McpStatusNotice: View {
    @CountsBody(McpStatusNotice.self)
    private var countsBody

    let read: SettingsRead<BridgeServerStatus>

    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        // The notice counts its body runs alone, as the row above it does.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        switch read.state {
        case .loaded(.error(let error)):
            MacNotice(
                title: error.mcpSummary,
                advice: nil,
                error: DisplayError(
                    line: error.mcpSummary,
                    detail: error.detail
                )
            )
            .settingsNoticeRow()
        case .failed(let failure):
            MacNotice(
                error: failure,
                action: failure.retryAction {
                    read.retry(reportingTo: bugReports)
                }
            )
        case .loading, .loaded:
            EmptyView()
        }
    }
}

extension BridgeServerError {
    fileprivate var mcpSummary: String {
        switch self {
        case .invalidConfig:
            String(localized: "Invalid MCP server configuration")
        case .credentialUnavailable:
            String(localized: "MCP token unavailable")
        case .portInUse, .bindFailed:
            String(localized: "MCP server could not start")
        case .serverFailed:
            String(localized: "MCP server stopped")
        }
    }
}
