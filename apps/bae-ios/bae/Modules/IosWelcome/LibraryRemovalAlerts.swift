import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The alerts of removing a library that isn't open from where libraries
/// are listed: the question `removal` asks, led by "Unsent changes will be
/// lost" when this iPhone holds some, and the failure of the count before it
/// or of the removal, with Retry when making the same call again can get
/// past it. Remove runs the removal, which goes on to its end even when the
/// screen goes, then lists the libraries again (`relist`). A removal that
/// left the store but not this iPhone's files for it goes to
/// `onFilesRemain`.
public struct LibraryRemovalAlerts: View {
    @CountsBody(LibraryRemovalAlerts.self)
    private var countsBody

    let removal: ClosedLibraryRemoval
    let relist: () async -> Void
    let onFilesRemain: (DisplayError?) -> Void

    public init(
        removal: ClosedLibraryRemoval,
        relist: @escaping () async -> Void,
        onFilesRemain: @escaping (DisplayError?) -> Void
    ) {
        self.removal = removal
        self.relist = relist
        self.onFilesRemain = onFilesRemain
    }

    @Environment(LibraryRemovals.self)
    private var removals

    public var body: some View {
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
                get: { removal.pending != nil },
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
            get: { removals.failed != nil },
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
