import BaeKit
import BaeKitServices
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
            LibraryRemovalPresentation(
                removal: removal,
                removals: removals,
                relist: relist,
                onFilesRemain: onFilesRemain
            )
        )
    }
}

/// Reads the decision to present independently of the library list.
private struct LibraryRemovalPresentation: ViewModifier {
    let removal: ClosedLibraryRemoval
    let removals: LibraryRemovals
    let relist: () async -> Void
    let onFilesRemain: (DisplayError?) -> Void

    func body(content: Content) -> some View {
        content.overlay {
            if let failed = removals.failed {
                LibraryRemovalAlerts(
                    presented: .failure(failed),
                    removal: removal,
                    removals: removals,
                    relist: relist,
                    onFilesRemain: onFilesRemain
                )
            }
            else if let pending = removal.pending {
                LibraryRemovalAlerts(
                    presented: .question(pending),
                    removal: removal,
                    removals: removals,
                    relist: relist,
                    onFilesRemain: onFilesRemain
                )
            }
        }
    }
}

/// The question or failure that the person can answer, and the actions
/// available for that decision.
private struct LibraryRemovalAlerts: View {
    @CountsBody(LibraryRemovalAlerts.self)
    private var countsBody

    enum Presented {
        case question(PendingRemoval)
        case failure(FailedRemoval)
    }

    let presented: Presented
    let removal: ClosedLibraryRemoval
    let removals: LibraryRemovals
    let relist: () async -> Void
    let onFilesRemain: (DisplayError?) -> Void

    var body: some View {
        Group {
            switch presented {
            case .question(let pending):
                question(pending)
            case .failure(let failed):
                failure(failed)
            }
        }
        .countsLayout(countsBody)
    }

    private func remove(_ confirmed: PendingRemoval) {
        Task {
            await removals.remove(closedLibrary: confirmed.library, losing: confirmed.loss)
                .value
            await relist()
            if removals.failed == nil, let unfinished = removals.unfinishedError {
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
            Task {
                await removals.finishRemoving(library: failed.library).value
                await relist()
            }
        }
    }

    private func question(_ pending: PendingRemoval) -> some View {
        IosAlert(
            Text("Remove \(pending.library.title) from this iPhone?"),
            message: Text(message(pending.loss)),
            isPresented: Binding(
                get: { true },
                set: { if !$0 { removal.answered() } }
            ),
            buttons: [
                IosAlertButton(Text("Cancel")),
                // Removing loses nothing, since the library stays in the
                // cloud, so it is the accent's preferred button.
                IosAlertButton(Text("Remove"), preferred: true) {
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
    private func message(_ loss: RemovalLoss) -> LocalizedStringKey {
        switch loss {
        case .counted:
            "The library will remain in the cloud and on your other devices."
        case .uncounted:
            "This library cannot be opened, so any changes on this iPhone that were not sent are lost. Its copy on this iPhone is deleted; if the library is kept in the cloud, it stays there."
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
                Text("Could not remove \(failed.library.title)"),
                message: Text(verbatim: failed.error.line),
                isPresented: isPresented,
                buttons: [
                    IosAlertButton(Text("Cancel")),
                    IosAlertButton(Text("Retry"), preferred: true) {
                        retry(failed)
                    },
                ]
            )
        }
        else {
            IosAlert(
                Text("Could not remove \(failed.library.title)"),
                message: Text(verbatim: failed.error.line),
                isPresented: isPresented,
                buttons: [IosAlertButton(Text("OK"), preferred: true)]
            )
        }
    }
}
