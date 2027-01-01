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
/// finished, each only when core sends one, and the steps and failure of a
/// reconnect the fix started. Until the status is first read it shows
/// nothing.
struct MacSyncStatus: View {
    @CountsBody(MacSyncStatus.self)
    private var countsBody

    let actions: SyncFixActions

    @Environment(SyncStatusStore.self)
    private var status
    @Environment(\.clockNow)
    private var clockNow

    /// The sign-in a fix runs. The block holds it, not the fix's button: core
    /// offers no fix while the setup the sign-in runs is under way, and only
    /// leaving the page cancels it.
    @State
    private var reconnection = StorageReconnection()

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
            let now = CurrentMoment.resolve(clockNow)
            let cause = shown.causeLine(now: now)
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
                if cause != nil || shown.fix != nil
                    || reconnection.isRunning || reconnection.error != nil
                {
                    VStack(
                        alignment: .leading,
                        spacing: ThemeSpace.related + ThemeSpace.line
                    ) {
                        if let cause {
                            VStack(
                                alignment: .leading,
                                spacing: ThemeSpace.inline
                            ) {
                                SyncCauseText(text: cause)
                                if let countdown = shown.causeCountdown {
                                    CountdownLine(
                                        countdown,
                                        text: .detail,
                                        color: Theme.textSecondary,
                                        alignment: .leading
                                    )
                                }
                            }
                        }
                        if let fix = shown.fix {
                            SyncFixButton(
                                fix: fix,
                                actions: actions,
                                reconnection: reconnection
                            )
                        }
                        if let steps = reconnection.steps {
                            MacProgressContainer(steps: steps.steps) {
                                EmptyView()
                            }
                        }
                        if let error = reconnection.error {
                            MacNotice(error: error)
                        }
                    }
                }
            }
            .onDisappear { reconnection.cancel() }
            if let lastSynced = shown.lastSyncedLine(now: now) {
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

/// The button of a sync state's fix, and the failure of what it runs. A
/// sign-in's steps and failure are `reconnection`'s, which the block shows.
/// The words of a button are the Mac's own; core says only which fix.
struct SyncFixButton: View {
    @CountsBody(SyncFixButton.self)
    private var countsBody

    let fix: BridgeSyncFix
    let actions: SyncFixActions
    let reconnection: StorageReconnection

    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.openURL)
    private var openURL
    @Environment(BugReports.self)
    private var bugReports
    #if BAE_OAUTH_PROVIDERS
        @Environment(CloudSyncSetup.self)
        private var cloudSyncSetup
    #endif

    @State
    private var error: DisplayError?

    var body: some View {
        Group {
            MacButton(verbatim: title, kind: .primary, action: run)
                .disabled(reconnection.isRunning)
            if let error {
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
            String(localized: "Update…")
        // The Mac's own account is the iCloud sign-in, so the press sets
        // storage up at once and no step opens first.
        case .signIn(.cloudKit):
            String(
                localized:
                    "Sign in to \(BridgeCloudProvider.cloudKit.displayName)"
            )
        case .signIn(let provider):
            String(localized: "Sign in to \(provider.displayName)…")
        case .enterAccessKey:
            String(localized: "Sign in to S3…")
        case .openSystemSettings, .turnOnLocalNetwork:
            String(localized: "Open System Settings…")
        case .resetDevice(_, let words):
            words.localizedLine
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
            openSystemSettings(.appleAccount)
        case .turnOnLocalNetwork:
            openSystemSettings(.localNetwork)
        case .resetDevice(let cause, _):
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
                self.error = logger.failure(
                    "a sync status action failed",
                    error
                )
            }
        }
    }

    /// A page of System Settings that a fix opens.
    private enum SystemSettingsPage {
        /// Where the person signs in to iCloud and manages its space. coven
        /// connects again by itself after a sign-in and retries full storage,
        /// so bae runs nothing when the person returns.
        case appleAccount
        /// Where the person lets bae use the local network.
        case localNetwork

        var url: URL {
            switch self {
            case .appleAccount:
                URL(
                    string:
                        "x-apple.systempreferences:com.apple.systempreferences.AppleIDSettings"
                )!
            case .localNetwork:
                URL(
                    string:
                        "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_LocalNetwork"
                )!
            }
        }
    }

    private func openSystemSettings(_ page: SystemSettingsPage) {
        let settings = page.url
        openURL(settings) { opened in
            guard !opened else { return }
            logger.warning("nothing opened System Settings at \(settings)")
            error = DisplayError(
                line: String(
                    localized: "System Settings did not open.",
                    comment:
                        "Sync settings: shown when Open System Settings… did not open System Settings."
                )
            )
        }
    }
}
