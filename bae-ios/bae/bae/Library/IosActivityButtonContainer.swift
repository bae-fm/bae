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
        let problems = ActivityProblems(
            app: launchProblems.problems,
            activity: store.activity,
            readFailed: store.error != nil,
            dismissed: dismissed
        )
        Group {
            if let state = state(problems) {
                IosActivityButton(state) {
                    isSheetShown = true
                }
            }
        }
        .sheet(isPresented: $isSheetShown) {
            IosSheet(
                Text(verbatim: localizedCoreString("core.activity.title")),
                end: .done
            ) {
                ActivitySheetContent(
                    problems: problems,
                    app: launchProblems.problems,
                    dismissed: $dismissed,
                    close: { isSheetShown = false }
                )
            }
            .presentationDetents([.medium, .large])
        }
    }

    /// The button's look: the warning mark while a problem needs the person,
    /// a spinner while bytes move, pause while a queue is held; no button
    /// with nothing moving, held or wrong.
    private func state(_ problems: ActivityProblems) -> IosActivityState? {
        if !problems.shown.isEmpty { return .attention }
        guard let activity = store.activity else { return nil }
        if activity.moving { return .moving }
        if activity.held { return .paused }
        return nil
    }
}

/// Which problems the Activity sheet lists and which of them the person
/// hasn't dismissed: the app's own, then a failure to read sync's state, then
/// sync's failure.
struct ActivityProblems {
    /// The listed problems the person hasn't dismissed, in the sheet's
    /// order.
    let shown: [ActivityProblemID]

    init(
        app: [AppProblem],
        activity: BridgeSyncActivity?,
        readFailed: Bool,
        dismissed: Set<ActivityProblemID>
    ) {
        var listed = app.map(\.id)
        if readFailed {
            listed.append(.syncStatusUnread)
        }
        if activity?.failure.flatMap({ DisplayError($0) }) != nil {
            listed.append(.syncFailure)
        }
        shown = listed.filter { !dismissed.contains($0) }
    }
}

/// The Activity sheet's problems and transfers. A tap on a problem closes
/// the sheet and opens an alert with its causes.
private struct ActivitySheetContent: View {
    let problems: ActivityProblems
    let app: [AppProblem]
    @Binding
    var dismissed: Set<ActivityProblemID>
    let close: () -> Void

    @Environment(SyncActivityStore.self)
    private var store
    @Environment(SessionMessages.self)
    private var messages
    @Environment(Sync.self)
    private var sync
    @Environment(Downloads.self)
    private var downloads

    var body: some View {
        IosActivity {
            ForEach(problems.shown, id: \.self) { id in
                if let problem = problem(id) {
                    Button {
                        close()
                        messages.show(problem)
                    } label: {
                        IosNotice(
                            Text(verbatim: problem.title),
                            tone: id == .syncFailure ? .warning : .danger,
                            look: .quiet,
                            onDismiss: { dismissed.insert(id) }
                        )
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                }
            }
        } transfers: {
            if let activity = store.activity {
                transfers(activity)
            }
        }
    }

    /// The problem `id` names, as its row and alert word it.
    private func problem(_ id: ActivityProblemID) -> AppProblem? {
        switch id {
        case .signInSettings, .libraryLoad:
            return app.first { $0.id == id }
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
            let paused = uploads.wait == .paused(by: .person)
            IosTransferLine(
                label: localizedCoreString("core.activity.uploading"),
                progress: .counted(
                    count: uploads.wait?.text ?? uploads.batch.text,
                    bar: store.bar(.uploads),
                    pause: IosTransferPause(paused: paused) {
                        messages.perform("set uploads paused") {
                            try await sync.setSyncPaused(!paused)
                        }
                    }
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
                )
            )
        }
    }
}
