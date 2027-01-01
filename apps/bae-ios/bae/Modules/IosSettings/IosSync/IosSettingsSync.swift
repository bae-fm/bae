import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosSettingsSync")

/// The Sync page: the state sync is in, with its cause, its fix and when
/// sync last finished, and the notices of what a fix runs; then the
/// library's cloud home, with Replace key on S3, or how this iPhone is
/// connected to the computer that keeps it, and its restore code. bae
/// makes the code as the page opens and drops it as the page closes. Replace
/// key and Sign in to S3 open the S3 key sheet.
public struct IosSettingsSync: View {
    @CountsBody(IosSettingsSync.self)
    private var countsBody

    let back: Text

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.openURL)
    private var openURL

    @State
    private var reveal = RestoreCodeReveal()
    @State
    private var keyReplacement = S3KeyReplacement()
    @State
    private var signIns = StorageReconnection()
    /// Why the last fix or Open in browser did nothing, until the next one
    /// runs.
    @State
    private var failure: DisplayError?
    @State
    private var presence = SyncPagePresence()
    /// What the S3 key sheet's fields hold as it opens.
    private var typed = S3KeyReplacementSheet.Typed()

    public init(back: Text) {
        self.back = back
    }

    #if DEBUG
    // periphery:ignore - called by baeShots
    /// The page with `keyReplacement` showing its sheet or its line, the
    /// sheet's fields holding `typed`, for a shot.
    public init(
        back: Text,
        keyReplacement: S3KeyReplacement,
        typed: S3KeyReplacementSheet.Typed
    ) {
        self.back = back
        _keyReplacement = State(initialValue: keyReplacement)
        self.typed = typed
    }
    #endif

    public var body: some View {
        IosScreen(Text("Sync"), back: back) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSyncStatusContainer(
                        keyReplacement: keyReplacement,
                        signIns: signIns,
                        presence: presence,
                        failure: $failure
                    )
                    SyncNotices(signIns: signIns, failure: failure)
                    if let location = configStore.storage {
                        if case .ownComputer = location {
                            KeptOn()
                        }
                        else {
                            cloudHome(location)
                        }
                        IosRestoreCodeContainer(reveal: reveal, location: location)
                    }
                }
                .padding(.bottom, ThemeSpace.section)
            }
        }
        // The code opens the library's cloud home, so bae makes it once the
        // page knows the library's storage, and drops it if the storage goes.
        .onChange(of: configStore.storage != nil, initial: true) { _, hasStorage in
            if hasStorage {
                reveal.open(sync: sync, counting: commandCount)
            }
            else {
                reveal.close()
            }
        }
        .onAppear { presence.isShown = true }
        .onDisappear {
            presence.isShown = false
            reveal.close()
        }
        .environmentSheet(
            isPresented: Binding(
                get: { keyReplacement.isOpen },
                set: { if !$0 { keyReplacement.cancel() } }
            )
        ) {
            S3KeyReplacementSheet(replacement: keyReplacement, typed: typed)
        }
        .countsLayout(countsBody)
    }

    private func cloudHome(_ location: BridgeStorageLocation) -> some View {
        IosCloudHome(
            location,
            keyId: accessKeyId,
            onReplaceKey: keyReplacement.open,
            onOpenFolder: { folder in
                failure = nil
                OpenFolderPage.open(folder, openURL: openURL, bugReports: bugReports) {
                    failure = $0
                }
            }
        ) {
            if let line = keyReplacement.line {
                S3KeyLineNotice(line: line, onDismiss: keyReplacement.dismissLine)
            }
        }
    }

    /// The id of the S3 access key the library records for the person.
    private var accessKeyId: String? {
        guard case .s3AccessKey(let keyId) = configStore.storageAccess else {
            return nil
        }
        return keyId
    }
}

/// Whether the Sync page shows, which a reconnect reads as it fails: the page
/// shows the failure while it shows, and the session's alert shows it once
/// the person has left.
@MainActor
final class SyncPagePresence {
    var isShown = false
}

/// How this iPhone is connected to the computer that keeps the library. While
/// it isn't, the page's status says so, and there is no section.
private struct KeptOn: View {
    @CountsBody(KeptOn.self)
    private var countsBody

    @Environment(SyncStatusStore.self)
    private var status

    var body: some View {
        Group {
            if case .keptOn(let computer, let route?) = status.snapshot?.cloudHome {
                IosKeptOn(computer, route: route)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The notices under the sync status: a storage setup that ended undone,
/// with Dismiss; the steps of a sign-in that runs; and why a fix failed.
private struct SyncNotices: View {
    @CountsBody(SyncNotices.self)
    private var countsBody

    let signIns: StorageReconnection
    let failure: DisplayError?

    var body: some View {
        Group(subviews: notices) { shown in
            if !shown.isEmpty {
                VStack(alignment: .leading, spacing: ThemeSpace.related) { shown }
                    .padding(.top, ThemeSpace.group)
                    .padding(.horizontal, ThemeSpace.edge)
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var notices: some View {
        UndoneSetupNotice()
        if let steps = signIns.steps {
            IosProgressContainer(steps: steps.steps) { EmptyView() }
        }
        if let error = failure ?? signIns.error {
            IosNotice(Text(verbatim: error.line), tone: .danger)
        }
    }
}

/// A storage setup that ended undone with no setup screen there to hear it,
/// such as one bae was stopped partway through: why, and Dismiss.
private struct UndoneSetupNotice: View {
    @CountsBody(UndoneSetupNotice.self)
    private var countsBody

    @Environment(SyncStatusStore.self)
    private var status
    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    /// The Dismiss running, which turns the button off; nil while none runs.
    @State
    private var dismissing: Task<Void, Never>?
    @Environment(\.commandCount)
    private var commandCount

    var body: some View {
        Group {
            if let undone = status.snapshot?.undoneSetup, let error = DisplayError(undone.error) {
                IosNotice(
                    Text(verbatim: error.line),
                    tone: .warning,
                    primary: IosNoticeButton(label: Text("Dismiss"), off: dismissing != nil) {
                        dismiss(undone.operation)
                    }
                )
            }
        }
        .countsLayout(countsBody)
    }

    private func dismiss(_ operation: Int64) {
        dismissing = UnansweredCommand.task(counting: commandCount) {
            defer { dismissing = nil }
            do { try await sync.dismissUndoneStorageSetup(operation) }
            catch {
                if let failure = logger.failure("Dismissing the undone setup failed", error) {
                    messages.show(failure)
                }
            }
        }
    }
}
