import BaeKit
import BaeKitViews
import SwiftUI

/// Where an import goes, as one pop-up of two choices: this Mac or the cloud.
/// The one stored choice, shown beside Import on the card, on the bulk pane's
/// Import row and in Settings.
public struct MacImportDestination: View {
    @CountsBody(MacImportDestination.self)
    private var countsBody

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
                MacPopUpOption(choice.titleResource, value: choice)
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

    /// The choice's name as the pop-up shows it, for the row's spoken name.
    public var title: String {
        String(localized: titleResource)
    }

    fileprivate var titleResource: LocalizedStringResource {
        switch self {
        case .thisDevice: "This Mac"
        case .cloud: "Cloud"
        }
    }
}
