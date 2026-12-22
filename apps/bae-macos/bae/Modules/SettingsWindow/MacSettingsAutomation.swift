import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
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

    init(
        copyToPasteboard: @escaping @MainActor (String) -> Void =
            SystemActions.copyToPasteboard
    ) {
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
    /// How many saves have started, which names each save.
    @State
    private var saves = 0
    @State
    private var portText: String
    /// The server's status, which only the Status row reads, so that a read
    /// redraws that row alone.
    @State
    private var statusRead: McpStatusRead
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
        _statusRead = State(initialValue: McpStatusRead(automation: automation))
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
        }
        .onChange(of: configStore.config.mcp.port) { _, port in
            portText = String(port)
        }
        .readOnAppear { readStatus() }
        .onDisappear { statusRead.cancel() }
        .tracksPresence(presence)
        .countsLayout(countsBody)
    }

    private var form: some View {
        Form {
            MacSection {
                MacRow("Enable MCP server") {
                    MacSwitch(
                        "Enable MCP server",
                        isOn: Binding(
                            get: { enabled },
                            set: { setEnabled($0) }
                        )
                    )
                }
                MacFieldRow("Port") {
                    MacPortField(draft: $portText)
                        .onSubmit(applyPort)
                    MacButton("Save", action: applyPort)
                        .disabled(isWorking)
                }
                McpStatusRow(
                    read: statusRead,
                    isWorking: isWorking,
                    refresh: refreshStatus
                )
                if let failure = statusRead.failure {
                    MacNotice(
                        title: failure.mcpSummary,
                        advice: nil,
                        error: DisplayError(
                            line: failure.mcpSummary,
                            detail: failure.detail
                        )
                    )
                    .settingsNoticeRow()
                }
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
        let replacesTask = heldEnabled != nil
        message = nil
        saves += 1
        let save = saves
        heldEnabled = HeldToggle(value: targetEnabled, save: save)
        let automation = automation
        let portText = portText
        let (presence, uiStore) = (presence, uiStore)
        configSave.replace(counting: commandCount) {
            do {
                do {
                    defer { releaseHeldEnabled(save: save) }
                    try await automation.setMcpServerConfig(
                        targetEnabled,
                        portText
                    )
                }
                try Task.checkCancellation()
                readStatus()
            }
            catch is CancellationError {
                logger.debug("MCP settings update task cancelled")
            }
            catch {
                logger.error(
                    "MCP settings update failed: \(String(reflecting: error))"
                )
                guard !Task.isCancelled else { return }
                // A save that this one cancelled may have stored its
                // settings and read no status.
                if replacesTask { readStatus() }
                guard
                    let failure = DisplayError(error)?
                        .rewording({
                            String(
                                localized:
                                    "Could not update MCP settings: \($0)"
                            )
                        })
                else { return }
                if presence.isOnScreen {
                    message = .error(failure)
                }
                else {
                    uiStore.showError(failure)
                }
            }
        }
    }

    private func clearErrorMessage() {
        if case .error = message {
            message = nil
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
                if presence.isOnScreen {
                    message = .error(failure)
                }
                else {
                    uiStore.showError(failure)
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

/// What a failed status read shows.
extension AutomationSettingsContent {
    private func showError(_ error: any Error) {
        guard let failure = DisplayError(error) else { return }
        message = .error(failure)
    }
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

/// The status reads.
extension AutomationSettingsContent {
    private func refreshStatus() {
        clearErrorMessage()
        readStatus()
    }

    private func readStatus() {
        statusRead.read(counting: commandCount, showError: showError)
    }
}

/// The MCP server's status as last read, and whether a read of it runs.
/// Settings' Automation pane reads it when it opens, after each save and on
/// Refresh. The Status row reads the status, and the pane reads only why a
/// server failed, which adds a row under it, so that a read that changes
/// neither redraws the Status row alone.
@MainActor
@Observable
final class McpStatusRead {
    private(set) var status: BridgeServerStatus = .disabled
    /// Why the server stopped, while the status says it failed.
    private(set) var failure: BridgeServerError?
    /// The read that runs now, while Refresh is off.
    private var running: Int?
    @ObservationIgnored
    private let automation: Automation
    @ObservationIgnored
    private let slot = CancellableTaskSlot()
    /// How many reads have started, which names each read.
    @ObservationIgnored
    private var reads = 0

    init(automation: Automation) {
        self.automation = automation
    }

    var isReading: Bool { running != nil }

    /// Reads the status in place of a read that runs, and counts the call in
    /// `commandCount`; a failed read goes to `showError`, unless a newer read
    /// replaced it.
    func read(
        counting commandCount: UnansweredCount?,
        showError: @escaping @MainActor (any Error) -> Void
    ) {
        reads += 1
        let read = reads
        running = read
        let automation = automation
        slot.replace(
            "MCP status read",
            counting: commandCount,
            work: { try await automation.getMcpServerStatus() },
            onSuccess: { [weak self] in self?.show($0) },
            onError: { error in
                logger.error(
                    "MCP status read failed: \(String(reflecting: error))"
                )
                guard !Task.isCancelled else { return }
                showError(error)
            },
            onFinish: { [weak self] in
                if self?.running == read { self?.running = nil }
            }
        )
    }

    func cancel() {
        slot.cancel()
    }

    private func show(_ status: BridgeServerStatus) {
        self.status = status
        if case .error(let error) = status {
            failure = error
        }
        else if failure != nil {
            failure = nil
        }
    }
}

/// The Status row of Settings' Automation pane: what the MCP server does now,
/// with Refresh.
struct McpStatusRow: View {
    @CountsBody(McpStatusRow.self)
    private var countsBody

    let read: McpStatusRead
    /// Whether a save or a token action runs, which turns Refresh off too.
    let isWorking: Bool
    let refresh: @MainActor () -> Void

    var body: some View {
        // The row counts its body runs alone, as `MacRow` does, so that the
        // settings box reads the row's placement.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow("Status") {
            HStack(spacing: ThemeSpace.group) {
                switch read.status {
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
                }
                MacButton("Refresh", action: refresh)
                    .disabled(isWorking || read.isReading)
            }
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
