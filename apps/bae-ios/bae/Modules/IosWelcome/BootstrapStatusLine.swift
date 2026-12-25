import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// What a running restore, join or reset waits on now, beside a spinner: a
/// step that counts draws its own bar in its place, and a wait for approval
/// is its step's to draw. Before the call says where it stands, `waiting`
/// names the call itself.
struct BootstrapStatusLine: View {
    @CountsBody(BootstrapStatusLine.self)
    private var countsBody

    let status: BridgeBootstrapStatus?
    let waiting: Text?

    var body: some View {
        Group {
            switch status {
            case nil:
                IosSpinner(waiting)
            case .signingIn(let provider):
                IosSpinner(Text("Signing in to \(provider.displayName)…"))
            case .opening, .loading:
                IosSpinner()
            case .connecting:
                IosSpinner(Text("Connecting…"))
            case .registering:
                IosSpinner(Text("Registering this device…"))
            case .committing:
                IosSpinner(Text("Finishing…"))
            case .pending(let records):
                VStack(spacing: ThemeSpace.related) {
                    IosSpinner(Text("Waiting…"))
                    ForEach(records, id: \.self) { record in
                        Text(verbatim: localizedCoreString(record.reason.key))
                            .themeText(.detail)
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
            case .waitingForApproval:
                EmptyView()
            }
        }
        .countsLayout(countsBody)
    }
}
