import BaeKit
import BaeKitViews
import Foundation
import Testing

@testable import ImportWindow
@testable import MacServices

/// What one row's menu offers: core's offers for that row, under its key.
@Suite("The import row's action offers")
struct ImportCandidateActionOfferTests {
    /// Each offer core sends for the row is one offer for that row, in the
    /// order core sends them, with the number of rows it applies to and
    /// whether it can run, as core sends them.
    @Test("a row's menu offers what core offers for the row")
    func aRowsMenuOffersWhatCoreOffers() {
        let key = Data([1, 2, 3])
        let offers = Self.offered.map {
            ImportCandidateActionOffer($0, rowKey: key)
        }

        #expect(offers.map(\.action) == [.revealFolder, .skip, .identify])
        #expect(offers.map(\.applicable) == [1, 1, 3])
        #expect(offers.map(\.enabled) == [true, true, false])
        #expect(offers.allSatisfy { $0.rowKey == key })
    }

    @Test(
        "a menu puts a divider between core's groups, and a selection's menu counts the folders"
    )
    @MainActor
    func aMenuPartsTheGroups() {
        // In core's order, which is the order above backwards.
        let offers = Self.offered.reversed()
            .map {
                ImportCandidateActionOffer($0, rowKey: nil)
            }
        func lines(isSelection: Bool) -> [String] {
            let menu = CandidateActionMenu(
                offers: offers,
                isSelection: isSelection
            )
            return CandidateActionMenuItems(menu: { menu }, onPerform: { _ in })
                .entries
                .map { entry in
                    switch entry {
                    case .item(let item): "\(item.title) \(!item.isDisabled)"
                    case .divider: "-"
                    case .header, .note, .submenu:
                        "a line that is no item or divider"
                    }
                }
        }

        #expect(
            lines(isSelection: false) == [
                "Identify false", "-", "Skip true", "-",
                "Reveal in Finder true",
            ]
        )
        #expect(
            lines(isSelection: true) == [
                "Identify selected (3) false", "-", "Skip selected (1) true",
                "-", "Reveal in Finder (1) true",
            ]
        )
    }

    private static let offered = [
        BridgeSelectionOffer(
            action: .revealFolder,
            count: 1,
            enabled: true,
            group: .folder
        ),
        BridgeSelectionOffer(
            action: .skip,
            count: 1,
            enabled: true,
            group: .placement
        ),
        BridgeSelectionOffer(
            action: .identify,
            count: 3,
            enabled: false,
            group: .metadata
        ),
    ]
}
