import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("MacSyncStatus")

/// What the buttons of a sync state's fix hand back to the settings window.
struct SyncFixActions {
    /// Shows the screen that offers resetting this device for the active
    /// library, for the cause sync stopped.
    let onResetDevice: (BridgeSyncResetCause) -> Void
    /// Closes the active library and asks for the person's new restore code,
    /// after another of their devices made it.
    let onRestoreFromCode: () -> Void
    /// Asks Sparkle for a newer version of the app.
    let onCheckForUpdates: () -> Void
    /// Asks whether to remove the active library from this Mac.
    let onRemoveLibrary: () -> Void
    /// Opens the S3 key sheet, for a new key for the library's S3 storage.
    let onEnterAccessKey: () -> Void
}

/// The top of the Sync page: the state in words and the color core gives it,
/// then its cause with any countdown under it, its fix and when sync last
/// finished, each only when core sends one. Until the status is first read
/// it shows nothing.
struct MacSyncStatus: View {
    @CountsBody(MacSyncStatus.self)
    private var countsBody

    let actions: SyncFixActions

    @Environment(SyncStatusStore.self)
    private var status
    @Environment(\.clockNow)
    private var clockNow

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if status.unreadable {
            MacRow("Status") {
                ToneDotValue(
                    text: String(localized: "Could not read sync status"),
                    tone: .danger
                )
            }
        }
        else if let shown = status.shown {
            // One row: the state, its cause and its fix are a single box
            // with no line between them, and only Last synced sits under a
            // divider.
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                MacRow("Status") {
                    ToneDotValue(
                        text: shown.statusLine,
                        tone: shown.statusTone
                    )
                }
                // The cause and the fix sit 6 under the status row and 8
                // apart, as the board's cause has 8 under it. With neither,
                // nothing sits under the row, not even the 6.
                if shown.causeLine != nil || shown.fix != nil {
                    VStack(
                        alignment: .leading,
                        spacing: ThemeSpace.related + ThemeSpace.line
                    ) {
                        if let cause = shown.causeLine {
                            VStack(
                                alignment: .leading,
                                spacing: ThemeSpace.inline
                            ) {
                                SyncCauseText(text: cause)
                                if let countdown = shown.causeCountdown {
                                    CountdownTimeline(countdown) { line in
                                        SyncCauseText(text: line)
                                            .monospacedDigit()
                                            .accessibilityAddTraits(
                                                .updatesFrequently
                                            )
                                    }
                                }
                            }
                        }
                        if let fix = shown.fix {
                            SyncFixButton(
                                fix: fix,
                                actions: actions
                            )
                        }
                    }
                }
            }
            if let lastSynced = shown.lastSyncedLine(
                now: CurrentMoment.resolve(clockNow)
            ) {
                MacRow("Last synced", value: lastSynced)
            }
        }
    }
}

/// A line of a sync state's cause, in the block's quieter text.
private struct SyncCauseText: View {
    @CountsBody(SyncCauseText.self)
    private var countsBody

    let text: String

    var body: some View {
        Text(text)
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .countsLayout(countsBody)
    }
}

/// The button of a sync state's fix, and the progress or failure of what it
/// runs. The words of a button are the Mac's own; core says only which fix.
struct SyncFixButton: View {
    @CountsBody(SyncFixButton.self)
    private var countsBody

    let fix: BridgeSyncFix
    let actions: SyncFixActions

    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.openURL)
    private var openURL
    @Environment(BugReports.self)
    private var bugReports
    #if BAE_OAUTH_PROVIDERS || BAE_CLOUDKIT
        @Environment(CloudSyncSetup.self)
        private var cloudSyncSetup
    #endif

    @State
    private var reconnection = StorageReconnection()
    @State
    private var error: DisplayError?

    var body: some View {
        Group {
            MacButton(verbatim: title, kind: .primary, action: run)
                .disabled(reconnection.isRunning)
                .onDisappear { reconnection.cancel() }
            if let steps = reconnection.steps {
                MacProgressContainer(steps: steps.steps) { EmptyView() }
            }
            if let error = error ?? reconnection.error {
                MacNotice(error: error)
            }
        }
        .countsLayout(countsBody)
    }

    private var title: String {
        switch fix {
        case .retryNow:
            localizedCoreString("core.activity.retry_now")
        case .reconnect:
            localizedCoreString("core.pending.action.reconnect")
        case .checkForUpdates:
            String(localized: "Check for updates…")
        case .signIn(let provider):
            String(localized: "Sign in to \(provider.displayName)…")
        case .enterAccessKey:
            String(localized: "Sign in to S3…")
        case .openSystemSettings:
            String(localized: "Open System Settings…")
        case .resetDevice:
            localizedCoreString("core.sync.reset_from_cloud")
        case .enterRestoreCode:
            localizedCoreString("core.sync.enter_restore_code")
        case .removeFromThisDevice:
            String(localized: "Remove from this Mac…")
        case .openInBrowser:
            String(localized: "Open in browser")
        }
    }

    private func run() {
        error = nil
        switch fix {
        case .retryNow:
            attempt {
                error = try await sync.nudges.retryNow().failure
            }
        case .reconnect:
            attempt { try await sync.reconnectSync() }
        case .checkForUpdates:
            actions.onCheckForUpdates()
        case .signIn:
            #if BAE_OAUTH_PROVIDERS
                reconnection.run(sync: sync, counting: commandCount) {
                    try await cloudSyncSetup.signInAgain($0)
                }
            #else
                preconditionFailure("sign-in needs the OAuth build")
            #endif
        case .enterAccessKey:
            actions.onEnterAccessKey()
        case .openSystemSettings:
            openSystemSettings()
        case .resetDevice(let cause):
            actions.onResetDevice(cause)
        case .enterRestoreCode:
            actions.onRestoreFromCode()
        case .removeFromThisDevice:
            actions.onRemoveLibrary()
        case .openInBrowser(let folder):
            OpenFolderPage.open(
                folder,
                openURL: openURL,
                bugReports: bugReports
            ) {
                error = $0
            }
        }
    }

    /// Run `operation`, showing its failure after.
    private func attempt(_ operation: @escaping () async throws -> Void) {
        UnansweredCommand.task(counting: commandCount) {
            do { try await operation() }
            catch {
                logger.error("\(String(reflecting: error))")
                self.error = DisplayError(error)
            }
        }
    }

    /// Open the system's sign-in for iCloud, and connect again once the
    /// person comes back to bae.
    private func openSystemSettings() {
        let settings = URL(
            string:
                "x-apple.systempreferences:com.apple.systempreferences.AppleIDSettings"
        )!
        NSWorkspace.shared.open(settings)
        #if BAE_CLOUDKIT
            reconnection.run(
                sync: sync,
                counting: commandCount,
                after: NSApplication.didBecomeActiveNotification
            ) {
                try await cloudSyncSetup.useCloudKit($0)
            }
        #endif
    }
}
