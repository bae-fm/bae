import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("IosSyncStatusContainer")

/// The top of the Sync page: the state in words and the tone core gives it,
/// its cause with any countdown under it, its fix and when sync last
/// finished, each only when core sends one, then what a fix runs: the steps
/// of a sign-in and why a fix failed. Until the status is first read it
/// shows nothing; a read that failed says so in the danger tone.
struct IosSyncStatusContainer: View {
    /// The library's storage, whose folder a fix opens.
    let location: BridgeStorageLocation?
    /// The S3 key sheet, which Sign in to S3 opens.
    let keyReplacement: S3KeyReplacement
    /// The sign-in to Dropbox or OneDrive a fix runs.
    let signIns: StorageReconnection
    /// Why the last fix did nothing, until the next one runs.
    @Binding
    var failure: DisplayError?

    @Environment(SyncStatusStore.self)
    private var status
    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.sessionActions)
    private var actions
    @Environment(\.openURL)
    private var openURL
    @Environment(\.currentMoment)
    private var now

    /// The reset whose question shows, once Reset from cloud prepared it.
    @State
    private var offered: BridgeDeviceReset?
    /// The reconnect a fix runs.
    @State
    private var reconnecting: Task<Void, Never>?

    /// Where bae's iPhone builds come from: bae ships them on GitHub.
    private static let releases = URL(string: "https://github.com/bae-fm/bae/releases")!

    var body: some View {
        Group {
            if status.unreadable {
                IosSyncStatus(Text("Could not read sync status"), tone: .danger)
            }
            else if let shown = status.shown {
                IosSyncStatus(
                    Text(verbatim: shown.statusLine),
                    tone: shown.statusTone,
                    cause: shown.iosCauseLine.map { Text(verbatim: $0) },
                    fix: shown.fix.flatMap(fix),
                    lastSynced: shown.lastSyncedLine(now: now).map { Text(verbatim: $0) }
                ) {
                    if let countdown = shown.causeCountdown {
                        CountdownTimeline(countdown) { Text(verbatim: $0) }
                    }
                }
            }
        }
        .resetConfirmation($offered, onReset: actions.resetDevice)
        .onDisappear {
            reconnecting?.cancel()
            signIns.cancel()
        }
    }

    /// The fix's row: its words, this app's own but for those core words,
    /// and what it runs. None for a fix the iPhone has no button for: iOS
    /// opens no iCloud sign-in from an app, and an edition with no providers
    /// signs in to none.
    private func fix(_ fix: BridgeSyncFix) -> IosSyncFix? {
        label(fix).map { IosSyncFix(label: $0) { run(fix) } }
    }

    private func label(_ fix: BridgeSyncFix) -> Text? {
        switch fix {
        case .retryNow:
            Text(verbatim: localizedCoreString("core.activity.retry_now"))
        case .reconnect:
            Text(verbatim: localizedCoreString("core.pending.action.reconnect"))
        case .checkForUpdates:
            Text("Update")
        case .signIn(let provider):
            provider == .s3 || actions.signInAgain != nil
                ? Text("Sign in to \(provider.displayName)") : nil
        case .enterAccessKey:
            Text("Sign in to S3")
        case .openSystemSettings:
            nil
        case .resetDevice:
            Text(verbatim: localizedCoreString("core.sync.reset_from_cloud"))
        case .enterRestoreCode:
            Text(verbatim: localizedCoreString("core.sync.enter_restore_code"))
        case .removeFromThisDevice:
            Text("Remove from this device")
        case .openInBrowser:
            Text("Open in browser")
        }
    }

    private func run(_ fix: BridgeSyncFix) {
        failure = nil
        switch fix {
        case .retryNow:
            messages.retrySync(sync.nudges.retryNow)
        case .reconnect:
            reconnecting?.cancel()
            reconnecting = Task {
                defer { reconnecting = nil }
                do { try await sync.reconnectSync() }
                catch {
                    logger.error("Reconnecting sync failed: \(String(reflecting: error))")
                    failure = DisplayError(error)
                }
            }
        case .checkForUpdates:
            openURL(Self.releases)
        case .signIn(.s3), .enterAccessKey:
            keyReplacement.open()
        case .signIn:
            guard let signInAgain = actions.signInAgain else {
                preconditionFailure("only an edition with providers offers their sign-in")
            }
            signIns.run(sync: sync, signInAgain)
        case .openSystemSettings:
            preconditionFailure("the iPhone offers no button for iCloud's sign-in")
        case .resetDevice:
            do {
                offered = try actions.prepareDeviceReset()
            }
            catch {
                logger.error("Preparing the reset failed: \(String(reflecting: error))")
                failure = DisplayError(error)
            }
        case .enterRestoreCode:
            actions.restoreFromCode()
        case .removeFromThisDevice:
            actions.leaveLibrary()
        case .openInBrowser:
            openFolderPage(location?.folderLabel, openURL: openURL, bugReports: bugReports) {
                failure = $0
            }
        }
    }
}
