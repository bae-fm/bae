import BaeKit
import SwiftUI

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacImportBulk`, one shot for each row of its preview.
    public static var macImportBulkScenes: [ShotScene] {
        [
            component(
                "mac.component.import-bulk.several",
                width: 842,
                height: 568
            ) {
                importBulk(height: 568)
            },
            component(
                "mac.component.import-bulk.to-the-cloud",
                width: 842,
                height: 568
            ) {
                importBulk(syncs: true, height: 568)
            },
            component(
                "mac.component.import-bulk.two-folders",
                width: 842,
                height: 568
            ) {
                importBulk(
                    selection: PreviewData.selectedImportTabPair(),
                    height: 568
                )
            },
            component(
                "mac.component.import-bulk.two-folders-combinable",
                width: 842,
                height: 568
            ) {
                importBulk(
                    selection: PreviewData.selectedImportTabPair(
                        combinable: true
                    ),
                    height: 568
                )
            },
            component(
                "mac.component.import-bulk.nothing-offered",
                width: 842,
                height: 568
            ) {
                let selection = ImportSelection()
                selection.apply(
                    BridgeSelectionSummary(count: 2, single: nil, offers: [])
                )
                return importBulk(selection: selection, height: 568)
            },
        ] + importBulkRunningScenes
    }

    /// `MacImportBulk` while its Identify action runs, ready once the
    /// selection holds the run.
    private static var importBulkRunningScenes: [ShotScene] {
        let running = RunningBulk()
        return [
            component(
                "mac.component.import-bulk.running",
                width: 842,
                height: 625,
                isReady: { running.selection?.running != nil },
                view: {
                    let selection = runningSelection()
                    running.selection = selection
                    return importBulk(selection: selection, height: 625)
                }
            )
        ]
    }

    /// A selection whose Identify action is under way, its bar at two
    /// folders of five and never finishing.
    @MainActor
    private static func runningSelection() -> ImportSelection {
        let selection = ImportSelection.onList(
            operations: .stub(
                progressStream: {
                    .bulkActionProgress(
                        holding: BridgeSelectionActionProgress(
                            completed: 2,
                            total: 5,
                            fraction: 0.4
                        )
                    )
                },
                run: { _, _, _, _ in try await Task.neverAnswers() }
            )
        )
        selection.start(.identify, uiStore: UiStore()) { _, run in
            _ = await run()
        }
        return selection
    }

    @MainActor
    private static func importBulk(
        syncs: Bool = false,
        selection: ImportSelection = ImportSelection(),
        height: CGFloat = 600
    ) -> some View {
        if selection.summary.count == 0 {
            selection.apply(PreviewData.fiveFolderSelectionSummary)
        }
        return importStores(
            MacImportBulk(
                onSelectDestination: { _ in },
                onPerform: { _ in }
            )
            .environment(selection)
            .frame(width: 842, height: height),
            syncs: syncs
        )
    }

    /// The selection of the running scene, which it keeps for `isReady`.
    @MainActor
    private final class RunningBulk {
        var selection: ImportSelection?
    }
}
