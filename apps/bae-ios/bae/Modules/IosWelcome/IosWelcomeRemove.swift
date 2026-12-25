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
        onFilesRemain: @escaping (DisplayError?) -> Void
    ) -> some View {
        modifier(
            LibraryRemovalAlertsInstall(
                removal: removal,
                removals: removals,
                relist: relist,
                onFilesRemain: onFilesRemain
            )
        )
    }
}

/// What the screen that lists libraries does after a removal. The alerts
/// take this one object for as long as the screen shows: SwiftUI cannot
/// compare closures, so closures passed to the alerts would rerun them each
/// time the screen made them.
@MainActor
private final class RemovalFollowUp {
    var relist: () async -> Void = {}
    var onFilesRemain: (DisplayError?) -> Void = { _ in }
}

private struct LibraryRemovalAlertsInstall: ViewModifier {
    let removal: ClosedLibraryRemoval
    let removals: LibraryRemovals
    let relist: () async -> Void
    let onFilesRemain: (DisplayError?) -> Void

    @State
    private var followUp = RemovalFollowUp()

    func body(content: Content) -> some View {
        followUp.relist = relist
        followUp.onFilesRemain = onFilesRemain
        return content.overlay {
            IosWelcomeRemove(removal: removal, removals: removals, followUp: followUp)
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
    let followUp: RemovalFollowUp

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
            await followUp.relist()
            if removals.failed == nil, let unfinished = removals.unfinishedError {
                followUp.onFilesRemain(unfinished)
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
                await followUp.relist()
            }
        }
    }

    private func question(_ pending: PendingRemoval) -> some View {
        IosAlert(
            String(localized: "Remove \(pending.library.title) from this iPhone?"),
            message: message(pending.loss),
            isPresented: Binding(
                get: { true },
                set: { if !$0 { removal.answered() } }
            ),
            buttons: [
                IosAlertButton(String(localized: "Cancel")),
                // Removing loses nothing, since the library stays in the
                // cloud, so it is the accent's preferred button.
                IosAlertButton(String(localized: "Remove"), preferred: true) {
                    remove(pending)
                },
            ]
        ) {
            if case .counted(holdsUnsent: true) = pending.loss {
                IosNotice(
                    Text("Unsent changes will be lost"),
                    tone: .warning,
                    look: .quiet
                )
            }
        }
    }

    /// What removing loses: nothing in the cloud, or, for a library that
    /// can't open, whatever this iPhone hadn't sent, uncounted.
    private func message(_ loss: RemovalLoss) -> String {
        switch loss {
        case .counted:
            String(localized: "The library will remain in the cloud and on your other devices.")
        case .uncounted:
            String(
                localized:
                    "This library cannot be opened, so any changes on this iPhone that were not sent are lost. Its copy on this iPhone is deleted; if the library is kept in the cloud, it stays there."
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
