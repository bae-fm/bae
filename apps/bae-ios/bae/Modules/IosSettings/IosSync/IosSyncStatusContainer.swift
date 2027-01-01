import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import IosWelcome
import SwiftUI
import os.log

private let logger = Logger.bae("IosSyncStatusContainer")

/// The top of the Sync page: the state in words and the tone core gives it,
/// its cause with any countdown under it, its fix and when sync last
/// finished, each only when core sends one, then what a fix runs: the steps
/// of a sign-in and why a fix failed. Until the status is first read it
/// shows nothing; a read that failed says so in the danger tone.
struct IosSyncStatusContainer: View {
    @CountsBody(IosSyncStatusContainer.self)
    private var countsBody

    /// The S3 key sheet, which Sign in to S3 opens.
    let keyReplacement: S3KeyReplacement
    /// The sign-in to Dropbox or OneDrive a fix runs.
    let signIns: StorageReconnection
    let presence: SyncPagePresence
    /// Why the last fix did nothing, until the next one runs.
    @Binding
    var failure: DisplayError?

    @Environment(SyncStatusStore.self)
    private var status
    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.sessionActions)
    private var actions
    @Environment(\.openURL)
    private var openURL
    @Environment(\.clockNow)
    private var clockNow

    /// The reset whose question shows, once the reset's row prepared it.
    @State
    private var offered: BridgeDeviceReset?

    /// Where bae's iPhone builds come from: bae ships them on GitHub.
    private static let releases = URL(string: "https://github.com/bae-fm/bae/releases")!
    /// bae's page in the Settings app. UIKit documents its string as a URL.
    private static let appSettings: URL = {
        guard let url = URL(string: UIApplication.openSettingsURLString) else {
            preconditionFailure("UIApplication.openSettingsURLString is not a URL")
        }
        return url
    }()

    var body: some View {
        Group {
            if status.unreadable {
                IosSyncStatus(Text("Could not read sync status"), tone: .danger)
            }
            else if let shown = status.shown {
                let now = CurrentMoment.resolve(clockNow)
                IosSyncStatus(
                    Text(verbatim: shown.statusLine),
                    tone: shown.statusTone,
                    cause: shown.iosCauseLine(now: now).map { Text(verbatim: $0) },
                    fix: shown.fix.flatMap(fix),
                    lastSynced: shown.lastSyncedLine(now: now).map { Text(verbatim: $0) },
                    countdown: shown.causeCountdown
                )
            }
        }
        .onDisappear { signIns.cancel() }
        .countsLayout(countsBody)
    }

    /// The fix's row: its words, this app's own but for those core words,
    /// and what it runs, which first clears why the last fix failed. None for
    /// a fix the iPhone has no button for: iOS opens no iCloud settings from
    /// an app, and an edition with no providers signs in to none.
    private func fix(_ fix: BridgeSyncFix) -> IosSyncFix? {
        switch fix {
        case .retryNow:
            row(Text(verbatim: localizedCoreString("core.activity.retry_now"))) {
                messages.retrySync(sync.nudges.retryNow)
            }
        case .reconnect:
            row(Text(verbatim: localizedCoreString("core.pending.action.reconnect")), reconnect)
        case .checkForUpdates:
            row(Text("Update")) { openURL(Self.releases) }
        case .signIn(.s3):
            row(Text("Sign in to S3"), keyReplacement.open)
        case .signIn(let provider):
            actions.signInAgain.map { signInAgain in
                row(Text("Sign in to \(provider.displayName)")) {
                    signIns.run(
                        sync: sync,
                        counting: commandCount,
                        signInAgain
                    )
                }
            }
        case .enterAccessKey:
            row(Text("Sign in to S3"), keyReplacement.open)
        case .openSystemSettings:
            nil
        case .turnOnLocalNetwork:
            row(Text("Open Settings")) {
                openURL(Self.appSettings)
            }
        case .resetDevice(_, let words):
            row(
                Text(verbatim: words.localizedLine),
                confirmation: .reset($offered, onReset: actions.resetDevice),
                prepareReset
            )
        case .enterRestoreCode:
            row(
                Text(verbatim: localizedCoreString("core.sync.enter_restore_code")),
                actions.restoreFromCode
            )
        case .removeFromThisDevice:
            row(Text("Remove from this device"), actions.leaveLibrary)
        case .openInBrowser(let folder):
            row(Text("Open in browser")) {
                OpenFolderPage.open(folder, openURL: openURL, bugReports: bugReports) {
                    failure = $0
                }
            }
        }
    }

    private func row(
        _ label: Text,
        confirmation: IosConfirmation? = nil,
        _ action: @escaping () -> Void
    ) -> IosSyncFix {
        IosSyncFix(label: label, confirmation: confirmation) {
            failure = nil
            action()
        }
    }

    /// Nothing cancels the reconnect: leaving the page leaves it running.
    private func reconnect() {
        let (sync, messages, presence) = (sync, messages, presence)
        UnansweredCommand.task(counting: commandCount) {
            do { try await sync.reconnectSync() }
            catch {
                let shown = logger.failure("Reconnecting sync failed", error)
                if presence.isShown {
                    failure = shown
                }
                else if let late = shown?
                    .rewording({ String(localized: "Could not reconnect sync: \($0)") })
                {
                    messages.show(late)
                }
            }
        }
    }

    private func prepareReset() {
        do {
            offered = try actions.prepareDeviceReset()
        }
        catch {
            failure = logger.failure("Preparing the reset failed", error)
        }
    }
}
