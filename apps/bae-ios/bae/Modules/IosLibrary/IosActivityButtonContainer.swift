import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The Activity button in the library screen's bar, by what this device is
/// doing and whether a problem needs the person, and the Activity sheet it
/// opens.
struct IosActivityButtonContainer: View {
    @CountsBody(IosActivityButtonContainer.self)
    private var countsBody

    @Environment(SyncActivityStore.self)
    private var store
    @Environment(\.launchProblems)
    private var launchProblems
    /// The problems the person dismissed, which stay out of the sheet and
    /// the button while they stay listed.
    @State
    private var dismissed: Set<ActivityProblemID> = []
    @State
    private var panel = ActivityPanelState()
    private var sheetDismissal = SheetDismissal()

    /// The Activity sheet's height, as the board draws it.
    private static var sheetHeight: CGFloat { 480 }

    var body: some View {
        // The sheet stays presented when its contents clear and the button disappears.
        ZStack {
            IosActivityButton(state(problems)) {
                panel.isOpen = true
            }
        }
        // The sheet's modifier makes the binding, so that this body reads
        // whether the sheet is open only for the button's mark.
        .environmentSheet(
            readingPresentation: { Bindable(panel).isOpen },
            onDismiss: sheetDismissal.didDismiss
        ) {
            IosSheet(
                Text(verbatim: localizedCoreString("core.activity.title")),
                end: .done,
                height: IosSheetHeight(points: Self.sheetHeight, orLarge: true)
            ) {
                IosActivitySheet(
                    dismissed: $dismissed,
                    close: closeSheet
                )
            }
        }
        .countsLayout(countsBody)
    }

    private func closeSheet(then action: @escaping () -> Void) {
        sheetDismissal.close(dismissing: { panel.isOpen = false }, then: action)
    }

    private var problems: ActivityProblems {
        ActivityProblems(
            app: launchProblems.problems,
            indicator: store.indicator,
            error: store.error,
            subsonic: nil,
            dismissed: dismissed
        )
    }

    /// The button's look: core's mark, and the warning mark beside it, or
    /// alone, while a problem needs the person.
    private func state(_ problems: ActivityProblems) -> IosActivityState {
        let mark: IosActivityState.Mark? = store.mark(panel: panel)
            .map {
                switch $0 {
                case .ring(let ring): .ring(store.share(of: ring))
                case .pause: .pause
                }
            }
        return IosActivityState(
            mark: mark,
            needsAttention: problems.needsAttention
        )
    }
}

/// The Activity sheet's problems and transfers. A tap on a problem closes
/// the sheet and opens an alert with its causes. Sync's own failure offers
/// Open sync settings, which closes the sheet and opens Settings at Library and then Sync, and a
/// tap on the pinning line closes it and opens the Pinning screen.
private struct IosActivitySheet: View {
    @CountsBody(IosActivitySheet.self)
    private var countsBody

    @Binding
    var dismissed: Set<ActivityProblemID>
    let close: (@escaping () -> Void) -> Void

    @Environment(SyncActivityStore.self)
    private var store
    @Environment(\.launchProblems)
    private var launchProblems
    @Environment(SessionMessages.self)
    private var messages
    @Environment(Downloads.self)
    private var downloads
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        let problems = ActivityProblems(
            app: launchProblems.problems,
            indicator: store.indicator,
            error: store.error,
            subsonic: nil,
            dismissed: dismissed
        )
        IosActivity {
            ForEach(problems.shown, id: \.self) { id in
                if let problem = problem(id) {
                    IosNotice(
                        Text(verbatim: problem.title),
                        tone: id == .syncFailure ? .warning : .danger,
                        look: .quiet,
                        primary: id == .syncFailure ? openSyncSettings : nil,
                        onDismiss: { dismissed.insert(id) },
                        onOpen: {
                            close { [messages] in messages.show(problem) }
                        }
                    )
                }
            }
        } transfers: {
            transfers()
        }
        .countsLayout(countsBody)
    }

    /// Open sync settings, which closes the sheet and opens Settings at
    /// Library, then Sync.
    private var openSyncSettings: IosNoticeButton {
        IosNoticeButton(
            label: Text(verbatim: localizedCoreString("core.activity.open_settings"))
        ) {
            close { [open] in
                open([.settings, .settingsPage(.library), .sync])
            }
        }
    }

    /// The problem `id` names, as its row and alert word it.
    private func problem(_ id: ActivityProblemID) -> AppProblem? {
        switch id {
        case .signInSettings, .libraryLoad:
            return launchProblems.problems.first { $0.id == id }
        case .syncStatusUnread:
            return store.error.map {
                AppProblem(
                    id: id,
                    title: String(localized: "Could not read sync status"),
                    advice: nil,
                    error: $0
                )
            }
        case .syncFailure:
            return store.indicator?.failure.flatMap { DisplayError($0) }
                .map { AppProblem(id: id, title: $0.line, advice: nil, error: $0) }
        case .fullDisk:
            return store.indicator?.fullDisk.flatMap { DisplayError($0) }
                .map {
                    AppProblem(
                        id: id,
                        title: localizedCoreString("core.activity.change_not_saved"),
                        advice: nil,
                        error: $0
                    )
                }
        case .subsonicNotRunning:
            return nil
        }
    }

    @ViewBuilder
    private func transfers() -> some View {
        if store.syncing {
            IosTransferLine(
                label: localizedCoreString("core.activity.syncing"),
                progress: store.barFailed(.syncingChanges)
                    ? .unread : .followed(bar: store.bar(.syncingChanges))
            )
        }
        if let uploads = store.uploads {
            IosTransferLine(
                label: localizedCoreString("core.activity.uploading"),
                progress: .counted(
                    count: uploads.wait?.text ?? uploads.batch.text,
                    bar: store.barFailed(.uploads) ? nil : store.bar(.uploads),
                    pause: nil
                )
            )
        }
        if let pins = store.pins {
            IosTransferLine(
                label: localizedCoreString("core.activity.pinning"),
                progress: .counted(
                    count: pins.wait?.text ?? pins.batch.text,
                    bar: store.barFailed(.pins) ? nil : store.bar(.pins),
                    pause: IosTransferPause(paused: pins.paused) {
                        messages.perform("set downloads paused") {
                            try await downloads.setDownloadsPaused(!pins.paused)
                        }
                    }
                ),
                onOpen: {
                    close { [open] in open(.pinning) }
                }
            )
        }
        if let metadata = store.metadata {
            IosTransferLine(
                label: localizedCoreString("core.activity.downloading_metadata"),
                progress: .tallied(count: metadata.countText, share: metadata.share)
            )
        }
    }
}
