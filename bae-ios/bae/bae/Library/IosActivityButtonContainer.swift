import BaeKit
import SwiftUI

/// The Activity button in the library screen's bar, by what sync does and
/// whether a problem needs the person, and the Activity sheet it opens.
struct IosActivityButtonContainer: View {
    @Environment(SyncActivityStore.self)
    private var store
    @Environment(\.launchProblems)
    private var launchProblems
    /// The problems the person dismissed, which stay out of the sheet and
    /// the button while they stay listed.
    @State
    private var dismissed: Set<ActivityProblemID> = []
    @State
    private var isSheetShown = false

    var body: some View {
        IosActivityButton(state(problems)) {
            isSheetShown = true
        }
        .sheet(isPresented: $isSheetShown) {
            IosSheet(
                Text(verbatim: localizedCoreString("core.activity.title")),
                end: .done
            ) {
                ActivitySheetContent(
                    dismissed: $dismissed,
                    close: { isSheetShown = false }
                )
            }
            .presentationDetents([.medium, .large])
        }
    }

    private var problems: ActivityProblems {
        ActivityProblems(
            app: launchProblems.problems,
            activity: store.activity,
            error: store.error,
            subsonic: nil,
            dismissed: dismissed
        )
    }

    /// The button's look: a spinner while bytes move or pause while a queue
    /// is held, and the warning mark beside either, or alone, while a problem
    /// needs the person; no button with nothing moving, held or wrong.
    private func state(_ problems: ActivityProblems) -> IosActivityState {
        let queue: IosActivityState.Queue? =
            if store.activity?.moving == true { .moving }
            else if store.activity?.held == true { .paused }
            else { nil }
        return IosActivityState(queue: queue, needsAttention: problems.needsAttention)
    }
}

/// The Activity sheet's problems and transfers. A tap on a problem closes
/// the sheet and opens an alert with its causes. Sync's own failure offers
/// Open sync settings, which closes the sheet and opens Settings at Library and then Sync, and a
/// tap on the pinning line closes it and opens the Pinning screen.
private struct ActivitySheetContent: View {
    @Binding
    var dismissed: Set<ActivityProblemID>
    let close: () -> Void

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
            activity: store.activity,
            error: store.error,
            subsonic: nil,
            dismissed: dismissed
        )
        IosActivity {
            ForEach(problems.shown, id: \.self) { id in
                if let problem = problem(id) {
                    // A tap on the notice's words opens the problem; Dismiss
                    // and Open sync settings stay buttons of their own.
                    let show = {
                        close()
                        messages.show(problem)
                    }
                    IosNotice(
                        Text(verbatim: problem.title),
                        tone: id == .syncFailure ? .warning : .danger,
                        look: .quiet,
                        primary: id == .syncFailure ? openSyncSettings : nil,
                        onDismiss: { dismissed.insert(id) }
                    )
                    // The tap sits behind the notice, so that the words stay
                    // text and Dismiss and Open sync settings stay buttons.
                    .background {
                        Color.clear
                            .contentShape(.rect)
                            .onTapGesture(perform: show)
                    }
                    .accessibilityAction(.default, show)
                }
            }
        } transfers: {
            if let activity = store.activity {
                transfers(activity)
            }
        }
    }

    /// Open sync settings, which closes the sheet and opens Settings at
    /// Library, then Sync.
    private var openSyncSettings: IosNoticeButton {
        IosNoticeButton(
            label: Text(verbatim: localizedCoreString("core.activity.open_settings"))
        ) {
            close()
            open(.settings)
            open(.settingsPage(.library))
            open(.sync)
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
            return store.activity?.failure.flatMap { DisplayError($0) }
                .map { AppProblem(id: id, title: $0.line, advice: nil, error: $0) }
        case .subsonicNotRunning:
            return nil
        }
    }

    @ViewBuilder
    private func transfers(_ activity: BridgeSyncActivity) -> some View {
        if activity.syncing {
            IosTransferLine(
                label: localizedCoreString("core.activity.syncing"),
                progress: .indeterminate
            )
        }
        if let uploads = activity.uploads {
            IosTransferLine(
                label: localizedCoreString("core.activity.uploading"),
                progress: .counted(
                    count: uploads.wait?.text ?? uploads.batch.text,
                    bar: store.bar(.uploads),
                    pause: nil
                )
            )
        }
        if let pins = activity.pins {
            IosTransferLine(
                label: localizedCoreString("core.activity.pinning"),
                progress: .counted(
                    count: pins.wait?.text ?? pins.batch.text,
                    bar: store.bar(.pins),
                    pause: IosTransferPause(paused: pins.paused) {
                        messages.perform("set downloads paused") {
                            try await downloads.setDownloadsPaused(!pins.paused)
                        }
                    }
                ),
                onOpen: {
                    close()
                    open(.pinning)
                }
            )
        }
    }
}
