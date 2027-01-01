import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// Where an import goes, as one pop-up of two choices: this Mac, or the cloud
/// or the computer that keeps the library.
/// The one stored choice, shown beside Import on the card, on the bulk pane's
/// Import row and in Settings.
public struct MacImportDestination: View {
    @CountsBody(MacImportDestination.self)
    private var countsBody

    @Environment(\.libraryHome)
    private var home

    let destination: BridgeImportDestination
    /// Send the destination the person picks.
    let select: (BridgeImportDestination) -> Void

    public init(
        destination: BridgeImportDestination,
        select: @escaping (BridgeImportDestination) -> Void
    ) {
        self.destination = destination
        self.select = select
    }

    public var body: some View {
        MacPopUpButton(
            "Import to",
            selection: destination,
            select: select
        ) {
            for choice in BridgeImportDestination.choices {
                MacPopUpOption(
                    verbatim: choice.title(home: home),
                    value: choice
                )
            }
        }
        .fixedSize()
        .countsLayout(countsBody)
    }
}

extension BridgeImportDestination {
    /// The choices in the order the pop-up lists them.
    static var choices: [BridgeImportDestination] {
        [.thisDevice, .cloud]
    }

    /// The choice's name as the pop-up shows it and the row speaks it, in a
    /// library kept at `home`.
    public func title(home: LibraryHome) -> String {
        switch self {
        case .thisDevice: String(localized: "This Mac")
        case .cloud: home.name
        }
    }
}
