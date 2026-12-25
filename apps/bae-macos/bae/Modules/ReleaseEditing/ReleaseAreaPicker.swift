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
    @Environment(BugReports.self)
    private var bugReports

    let area: BridgeReleaseArea?
    /// Starts the task of each choice's write.
    let changeTasks: ChangeTasks
    let write: @MainActor (BridgePressingFactEdit) async -> Void

    var body: some View {
        MacButton(
            kind: .plain,
            menu: {
                Self.menu(
                    area: area,
                    reportingTo: bugReports,
                    choose: choose
                )
            }
        ) {
            FactMenuLabel(text: areaName)
        }
        .fixedSize()
        .accessibilityValue(Text(verbatim: FactMenuLabel.shown(areaName)))
        .countsLayout(countsBody)
    }

    private var areaName: String? {
        area?.text(reportingTo: bugReports)
    }

    /// The lines of the picker's menu: no answer, the countries, the regions.
    @MainActor
    @MacMenuBuilder
    static func menu(
        area: BridgeReleaseArea?,
        reportingTo bugReporter: any BridgeBugReporter,
        choose: @escaping @MainActor (BridgeReleaseArea?) -> Void
    ) -> [MacMenuEntry] {
        MacMenuItem(
            verbatim: FactMenuLabel.shown(nil),
            checked: area == nil
        ) { choose(nil) }
        MacMenuSection("Countries") {
            for country in byName(
                bridgeCountryCodes().map { .country(code: $0) },
                reportingTo: bugReporter
            ) {
                MacMenuItem(
                    verbatim: country.name,
                    checked: area == country.area
                ) { choose(country.area) }
            }
        }
        MacMenuSection("Regions") {
            for region in byName(
                bridgeRegions().map { .region(region: $0) },
                reportingTo: bugReporter
            ) {
                MacMenuItem(
                    verbatim: region.name,
                    checked: area == region.area
                ) { choose(region.area) }
            }
        }
    }

    /// The areas with their names, sorted by name in the reader's language —
    /// the order a person looks one up in.
    private static func byName(
        _ areas: [BridgeReleaseArea],
        reportingTo bugReporter: any BridgeBugReporter
    ) -> [(area: BridgeReleaseArea, name: String)] {
        areas
            .map { ($0, $0.text(reportingTo: bugReporter)) }
            .sorted {
                $0.1.localizedStandardCompare($1.1) == .orderedAscending
            }
    }

    private func choose(_ area: BridgeReleaseArea?) {
        changeTasks.start(counting: commandCount) {
            await write(.area(area: area))
        }
    }
}
