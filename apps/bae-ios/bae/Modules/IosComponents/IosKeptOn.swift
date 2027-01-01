import BaeKit
import BaeKitViews
import SwiftUI

/// A library that one of the person's computers keeps, on the Sync page: the
/// computer's name over how this iPhone is connected to it. The welcome
/// screen's library details name the computer in one row of their list
/// (`IosRow.init(storageProvider:)`).
public struct IosKeptOn: View {
    @CountsBody(IosKeptOn.self)
    private var countsBody

    private let computer: String
    private let route: BridgeComputerRoute

    public init(_ computer: String, route: BridgeComputerRoute) {
        self.computer = computer
        self.route = route
    }

    public var body: some View {
        IosSection(Text(verbatim: KeptLibraryWords.keptOn(computer))) {
            IosList {
                IosRow(
                    Text(verbatim: KeptLibraryWords.connection),
                    value: Text(verbatim: route.words)
                )
            }
        }
        .countsLayout(countsBody)
    }
}
