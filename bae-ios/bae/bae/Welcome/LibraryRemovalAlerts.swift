import BaeKit
import SwiftUI

/// The alerts of removing a library from where libraries are listed: the
/// question, led by "Unsent changes will be lost" when this iPhone holds
/// some, and the failure of the count before it or of the removal, with
/// Retry when making the same call again can get past it.
struct LibraryRemovalAlerts: View {
    @Binding
    var pending: PendingRemoval?
    let failed: FailedRemoval?
    let onRemove: (PendingRemoval) -> Void
    let onRetry: (FailedRemoval) -> Void
    let onDismissFailure: () -> Void

    var body: some View {
        if let failed {
            failure(failed)
        }
        else if let pending {
            question(pending)
        }
    }

    private func question(_ pending: PendingRemoval) -> some View {
        IosAlert(
            Text("Remove \(pending.library.title) from this iPhone?"),
            message: Text(message(pending.loss)),
            isPresented: Binding(
                get: { self.pending != nil },
                set: { if !$0 { self.pending = nil } }
            ),
            buttons: [
                IosAlertButton(Text("Cancel")),
                // Removing loses nothing, since the library stays in the
                // cloud, so it is the accent's preferred button.
                IosAlertButton(Text("Remove"), preferred: true) {
                    onRemove(pending)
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
            get: { self.failed != nil },
            set: { if !$0 { onDismissFailure() } }
        )
        if failed.error.offersRetry {
            IosAlert(
                Text("Could not remove \(failed.library.title)"),
                message: Text(verbatim: failed.error.line),
                isPresented: isPresented,
                buttons: [
                    IosAlertButton(Text("Cancel")),
                    IosAlertButton(Text("Retry"), preferred: true) {
                        onRetry(failed)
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
