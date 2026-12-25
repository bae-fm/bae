import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

/// Where the pressing was released: no answer, a country, or a region.
struct ReleaseAreaPicker: View {
    @CountsBody(ReleaseAreaPicker.self)
    private var countsBody

    @Environment(\.commandCount)
    private var commandCount

    let area: BridgeReleaseArea?
    /// Starts the task of each choice's write.
    let changeTasks: ChangeTasks
    let write: @MainActor (BridgePressingFactEdit) async -> Void

    /// Countries and regions, each sorted by its name in the reader's
    /// language — the order a person looks one up in.
    private static let countries: [BridgeReleaseArea] =
        bridgeCountryCodes()
        .map { BridgeReleaseArea.country(code: $0) }
        .sorted {
            $0.text.localizedStandardCompare($1.text) == .orderedAscending
        }
    private static let regions: [BridgeReleaseArea] =
        bridgeRegions()
        .map { BridgeReleaseArea.region(region: $0) }
        .sorted {
            $0.text.localizedStandardCompare($1.text) == .orderedAscending
        }

    var body: some View {
        MacButton(
            kind: .plain,
            menu: { Self.menu(area: area, choose: choose) }
        ) {
            FactMenuLabel(text: area?.text)
        }
        .fixedSize()
        .accessibilityValue(Text(verbatim: FactMenuLabel.shown(area?.text)))
        .countsLayout(countsBody)
    }

    /// The lines of the picker's menu: no answer, the countries, the regions.
    @MainActor
    @MacMenuBuilder
    static func menu(
        area: BridgeReleaseArea?,
        choose: @escaping @MainActor (BridgeReleaseArea?) -> Void
    ) -> [MacMenuEntry] {
        MacMenuItem(
            verbatim: FactMenuLabel.shown(nil),
            checked: area == nil
        ) { choose(nil) }
        MacMenuSection("Countries") {
            for country in countries {
                MacMenuItem(
                    verbatim: country.text,
                    checked: area == country
                ) { choose(country) }
            }
        }
        MacMenuSection("Regions") {
            for region in regions {
                MacMenuItem(
                    verbatim: region.text,
                    checked: area == region
                ) { choose(region) }
            }
        }
    }

    private func choose(_ area: BridgeReleaseArea?) {
        changeTasks.start(counting: commandCount) {
            await write(.area(area: area))
        }
    }
}
