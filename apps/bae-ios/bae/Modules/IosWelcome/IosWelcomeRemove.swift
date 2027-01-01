import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

extension View {
    /// Present the question or failure for this list's removal.
    public func libraryRemovalAlerts(
        removal: ClosedLibraryRemoval,
        removals: LibraryRemovals,
        relist: @escaping () async -> Void,
        onFilesRemain: ((BridgeUnfinishedRemoval) -> Void)? = nil
    ) -> some View {
        modifier(
            LibraryRemovalAlertsInstall(
                removal: removal,
                removals: removals,
                followUp: RemovalFollowUp(relist: relist, onFilesRemain: onFilesRemain)
            )
        )
    }
}

/// What the screen that lists libraries does after a removal.
private struct RemovalFollowUp {
    let relist: () async -> Void
    /// Goes on to a screen that says why a removal left files; nil where the
    /// screen that lists libraries says it itself.
    let onFilesRemain: ((BridgeUnfinishedRemoval) -> Void)?
}

private struct LibraryRemovalAlertsInstall: ViewModifier {
    let removal: ClosedLibraryRemoval
    let removals: LibraryRemovals
    let followUp: RemovalFollowUp

    @State
    private var latest = LatestActionSlot<RemovalFollowUp>()

    func body(content: Content) -> some View {
        let kept = latest.keep(followUp)
        return content.overlay {
            IosWelcomeRemove(removal: removal, removals: removals, followUp: kept)
        }
    }
}

/// The question or failure that the person can answer, and the actions
/// available for that decision.
private struct IosWelcomeRemove: View {
    @CountsBody(IosWelcomeRemove.self)
    private var countsBody

    let removal: ClosedLibraryRemoval
    let removals: LibraryRemovals
    let followUp: LatestAction<RemovalFollowUp>

    var body: some View {
        Group {
            if let failed = removals.failed {
                failure(failed)
            }
            else if let pending = removal.pending {
                question(pending)
            }
        }
        .countsLayout(countsBody)
    }

    private func remove(_ confirmed: PendingRemoval) {
        UnansweredCommand.task(counting: removals.unanswered) {
            await removals.remove(closedLibrary: confirmed.library, losing: confirmed.loss)
                .value
            await followUp.run.relist()
            if removals.failed == nil, let unfinished = removals.unfinished,
                let onFilesRemain = followUp.run.onFilesRemain
            {
                removals.dismissUnfinished()
                onFilesRemain(unfinished)
            }
        }
    }

    /// Run again what `failed` stopped at: the count, the removal the person
    /// confirmed, or the finishing of one that stopped partway.
    private func retry(_ failed: FailedRemoval) {
        removals.dismissFailure()
        switch failed.retry {
        case .ask:
            removal.ask(failed.library, in: removals)
        case .remove(let loss):
            remove(PendingRemoval(library: failed.library, loss: loss))
        case .finish:
            UnansweredCommand.task(counting: removals.unanswered) {
                await removals.finishRemoving(library: failed.library).value
                await followUp.run.relist()
            }
        }
    }

    private func question(_ pending: PendingRemoval) -> some View {
        IosAlert(
            String(localized: "Remove \(pending.library.title) from this iPhone?"),
            message: message(pending),
            isPresented: Binding(
                get: { true },
                set: { if !$0 { removal.answered() } }
            ),
            buttons: [
                IosAlertButton(String(localized: "Cancel")),
                // Removing loses nothing, since the library stays where it is
                // kept, so it is the accent's preferred button.
                IosAlertButton(String(localized: "Remove"), preferred: true) {
                    remove(pending)
                },
            ]
        ) {
            if case .counted(holdsUnsent: true, _) = pending.loss {
                IosNotice(
                    Text("Unsent changes will be lost"),
                    tone: .warning,
                    look: .quiet
                )
            }
        }
    }

    /// What removing loses: nothing in the cloud or on the computer that keeps
    /// the library, or, for a library that can't open, whatever this iPhone
    /// hadn't sent, uncounted. While that computer does not answer, this
    /// iPhone leaves without telling it.
    private func message(_ pending: PendingRemoval) -> String {
        switch pending.loss {
        case .counted(_, let computer?):
            String(
                localized:
                    "\(computer) does not answer. bae will remove the library from this iPhone, which stays in the library’s list of devices."
            )
        case .counted(_, nil):
            if case .openable(storage: .ownComputer(let computer?)) = pending.library.state {
                KeptLibraryWords.remains(on: computer)
            }
            else {
                String(localized: "The library will remain in the cloud and on your other devices.")
            }
        case .uncounted:
            String(
                localized:
                    "This library cannot be opened, so any changes on this iPhone that were not sent are lost. Its copy on this iPhone is deleted; if the library is kept in the cloud or on a computer, it stays there."
            )
        }
    }

    @ViewBuilder
    private func failure(_ failed: FailedRemoval) -> some View {
        let isPresented = Binding(
            get: { true },
            set: { if !$0 { removals.dismissFailure() } }
        )
        if failed.error.offersRetry {
            IosAlert(
                String(localized: "Could not remove \(failed.library.title)"),
                message: failed.error.line,
                isPresented: isPresented,
                buttons: [
                    IosAlertButton(String(localized: "Cancel")),
                    IosAlertButton(String(localized: "Retry"), preferred: true) {
                        retry(failed)
                    },
                ]
            )
        }
        else {
            IosAlert(
                String(localized: "Could not remove \(failed.library.title)"),
                message: failed.error.line,
                isPresented: isPresented,
                buttons: [IosAlertButton(String(localized: "OK"), preferred: true)]
            )
        }
    }
}
