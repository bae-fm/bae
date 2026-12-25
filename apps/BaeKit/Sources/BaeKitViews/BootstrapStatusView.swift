import BaeKit
import SwiftUI

/// What a running restore or join is doing, and anything coven is waiting on.
/// A step that counts, opening or loading, is drawn by the native line that
/// follows the call's steps, which stands in for this view while it runs.
public struct BootstrapStatusView: View {
    @CountsBody(BootstrapStatusView.self)
    private var countsBody

    private let status: BridgeBootstrapStatus

    public init(status: BridgeBootstrapStatus) {
        self.status = status
    }

    public var body: some View {
        Group {
            switch status {
            case .signingIn(let provider):
                progress(
                    "Signing in to \(provider.displayName) in your browser…"
                )
            case .opening, .loading:
                // The step's own line takes over as soon as it draws.
                MacSpinner()
            case .connecting:
                progress("Connecting…")
            case .waitingForApproval:
                // The join's step draws the confirmation number and the line it
                // waits on.
                EmptyView()
            case .registering:
                progress("Registering this device…")
            case .committing:
                progress("Finishing…")
            case .pending(let records):
                VStack(alignment: .leading, spacing: ThemeSpace.related) {
                    progress("Waiting…")
                    PendingRecordsView(records: records)
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func progress(_ title: LocalizedStringKey) -> some View {
        MacSpinner(title)
    }
}
