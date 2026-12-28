import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// What bae needs the person for and what it is moving, as the Activity
/// panel lists it: each problem not dismissed first, a quiet row with an ×
/// whose click opens its details, then the transfer lines with a button to the
/// Storage Manager under them, or that everything is up to date. Each
/// section is a titled box on the surface colour, as the settings panes draw
/// theirs.
struct MacActivity: View {
    @CountsBody(MacActivity.self)
    private var countsBody

    let problems: ActivityProblems
    /// The app's own problems, which `problems` lists by kind.
    let app: [AppProblem]
    @Binding
    var dismissed: Set<ActivityProblemID>
    /// Opens the sync settings, where sync's failure is fixed.
    let onOpenSettings: () -> Void
    /// Opens the Storage Manager, where each transfer is listed.
    let onOpenStorageManager: () -> Void
    /// What the Subsonic server is doing, which a row lists while it is on
    /// and not running.
    let subsonic: BridgeSubsonicStatus
    /// Opens the Subsonic settings, where why it isn't running is fixed.
    let onOpenSubsonicSettings: () -> Void

    @Environment(SyncActivityStore.self)
    private var store

    var body: some View {
        let showsTransfers =
            store.syncing || store.hasQueueLine || store.metadata != nil
        VStack(alignment: .leading, spacing: 0) {
            if problems.needsAttention {
                SettingsTitledBox(
                    title: Text(localizedCoreString("core.activity.attention"))
                ) {
                    ForEach(problems.shown, id: \.self) { id in
                        problem(id)
                            .settingsRowInset(0)
                            .settingsRowAsTallAsContent()
                    }
                }
                .padding(.top, Self.sectionGap)
            }
            if showsTransfers {
                SettingsTitledBox(title: Text("Transfers")) {
                    TransferRows(store: store)
                        .settingsRowInset(0)
                }
                .padding(.top, Self.sectionGap)
                if store.hasQueueLine {
                    MacButton(
                        verbatim: String(localized: "Open storage manager"),
                        action: onOpenStorageManager
                    )
                    .controlSize(.small)
                    .padding(.top, ThemeSpace.group)
                }
            }
            if !problems.needsAttention, !showsTransfers {
                SettingsTitledBox(title: nil) {
                    Text(localizedCoreString("core.activity.idle"))
                        .foregroundStyle(Theme.textSecondary)
                }
                .padding(.top, Self.sectionGap)
            }
        }
        .countsLayout(countsBody)
    }

    /// The space above each section.
    private static let sectionGap = SettingsTitledBox<EmptyView>.sectionGap

    @ViewBuilder
    private func problem(_ id: ActivityProblemID) -> some View {
        let dismiss = { _ = dismissed.insert(id) }
        switch id {
        case .signInSettings, .libraryLoad:
            if let problem = app.first(where: { $0.id == id }) {
                MacNotice(
                    title: problem.title,
                    advice: problem.advice,
                    error: problem.error,
                    look: .quiet,
                    detailsOpening: .row,
                    onDismiss: dismiss
                )
            }
        case .syncStatusUnread:
            if let error = store.error {
                MacNotice(
                    title: String(localized: "Could not read sync status"),
                    advice: nil,
                    error: error,
                    look: .quiet,
                    detailsOpening: .row,
                    onDismiss: dismiss
                )
            }
        case .fullDisk:
            fullDiskProblem(dismiss: dismiss)
        case .subsonicNotRunning:
            subsonicProblem(dismiss: dismiss)
        case .syncFailure:
            if let failure = store.indicator?.failure,
                let displayed = DisplayError(failure)
            {
                MacNotice(
                    error: displayed,
                    tone: .warning,
                    look: .quiet,
                    action: ErrorAction(
                        verbatim: localizedCoreString(
                            "core.activity.open_settings"
                        ),
                        perform: onOpenSettings
                    ),
                    buttons: .below,
                    detailsOpening: .row,
                    onDismiss: dismiss
                )
            }
        }
    }

    /// A full disk that stopped a write, with its line and causes in the alert
    /// its row opens.
    @ViewBuilder
    private func fullDiskProblem(dismiss: @escaping () -> Void) -> some View {
        if let failure = store.indicator?.fullDisk,
            let displayed = DisplayError(failure)
        {
            MacNotice(
                title: localizedCoreString("core.activity.change_not_saved"),
                advice: nil,
                error: displayed,
                look: .quiet,
                detailsOpening: .row,
                onDismiss: dismiss
            )
        }
    }

    /// The Subsonic server switched on and not running, with why in the alert
    /// its row opens.
    @ViewBuilder
    private func subsonicProblem(dismiss: @escaping () -> Void) -> some View {
        if case .notRunning(let causes, let tone) = subsonic {
            let title = String(localized: "Subsonic server is not running")
            let names = NetworkNames.current()
            MacNotice(
                title: title,
                advice: nil,
                error: DisplayError(
                    line: title,
                    detail: causes.map { $0.line(names: names) }
                        .joined(separator: "\n")
                ),
                tone: tone.statusTone,
                look: .quiet,
                action: ErrorAction(
                    "Open Subsonic settings",
                    perform: onOpenSubsonicSettings
                ),
                buttons: .below,
                detailsOpening: .row,
                onDismiss: dismiss
            )
        }
    }
}

extension SyncActivityStore {
    /// A queue's line shows: its batch holds a release.
    fileprivate var hasQueueLine: Bool {
        uploads != nil || pins != nil || movingToThisDevice != nil
    }
}

/// Syncing changes, with a bar of what sync has moved, or the moving bar while
/// nothing counts it, then the Uploading, Pinning and Moving to This Mac lines, each
/// while its batch holds a release, counting its releases done or showing
/// what holds its queue back in the count's place, with a bar of its batch's
/// bytes. Each queue's line ends in the button that pauses it. Last, the
/// Downloading metadata line, while anyone is left to download, counting its
/// people done or showing what the downloads wait for, with a bar of the
/// people done.
private struct TransferRows: View {
    @CountsBody(TransferRows.self)
    private var countsBody

    /// Each line's own read, and the bar of its batch's bytes.
    let store: SyncActivityStore

    var body: some View {
        Group {
            if store.syncing {
                MacTransferLine(
                    title: localizedCoreString("core.activity.syncing"),
                    count: nil,
                    queue: nil,
                    // A failed read of the bar leaves the track empty, as it
                    // does a queue's line.
                    bar: store.barFailed(.syncingChanges)
                        ? .share(0)
                        : .followedOrMoving(store.bar(.syncingChanges))
                )
            }
            if let uploads = store.uploads {
                MacTransferLine(
                    title: localizedCoreString("core.activity.uploading"),
                    count: uploads.wait?.text ?? uploads.batch.text,
                    queue: .init(.uploads, paused: uploads.paused),
                    bar: .followed(store.bar(.uploads))
                )
            }
            if let pins = store.pins {
                MacTransferLine(
                    title: localizedCoreString("core.activity.pinning"),
                    count: pins.wait?.text ?? pins.batch.text,
                    queue: .init(.downloads, paused: pins.paused),
                    bar: .followed(store.bar(.pins))
                )
            }
            if let movingToThisDevice = store.movingToThisDevice {
                MacTransferLine(
                    title: localizedCoreString(
                        "core.activity.moving_to_this_device"
                    ),
                    count: movingToThisDevice.wait?.text
                        ?? movingToThisDevice.batch.text,
                    queue: .init(.downloads, paused: movingToThisDevice.paused),
                    bar: .followed(store.bar(.movingToThisDevice))
                )
            }
            if let metadata = store.metadata {
                MacTransferLine(
                    title: localizedCoreString(
                        "core.activity.downloading_metadata"
                    ),
                    count: metadata.countText,
                    queue: nil,
                    bar: .share(metadata.share)
                )
            }
        }
        .countsLayout(countsBody)
    }
}
