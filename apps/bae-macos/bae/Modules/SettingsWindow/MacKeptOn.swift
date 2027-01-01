import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// What the Sync page shows in place of the cloud home while another computer
/// keeps the library: how this Mac is connected to it. While it isn't, the
/// page's status says so, and there is no section.
struct MacKeptOn: View {
    @CountsBody(MacKeptOn.self)
    private var countsBody

    @Environment(SyncStatusStore.self)
    private var syncStatus

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if case .keptOn(let computer, let route?) = syncStatus.snapshot?
            .cloudHome
        {
            MacSection {
                MacRow("Connection", value: route.words)
            } header: {
                Text("Kept on \(computer)")
            }
        }
    }
}

extension BridgeComputerRoute {
    fileprivate var words: String {
        switch self {
        case .localNetwork: String(localized: "On your local network")
        case .internet: String(localized: "Over the internet")
        }
    }
}
