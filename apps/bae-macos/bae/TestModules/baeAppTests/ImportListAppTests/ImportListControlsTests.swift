import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ImportWindow
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The import list's buttons for the work that runs, and their popovers.
@MainActor
@Suite("Import list's running work buttons")
struct ImportListControlsTests {
    private static let workButtons = [
        "Identifying",
        "Importing\u{2026}",
        localizedCoreString("ui.import.scan.activity"),
    ]

    @Test("A button shows only while its work runs")
    func aButtonShowsOnlyWhileItsWorkRuns() async throws {
        try await ImportListFixture.open { run in
            for name in Self.workButtons {
                #expect(try run.element(named: name, as: .button) == nil)
            }

            try await Self.startAllWork(in: run)
            for name in Self.workButtons {
                #expect(try run.element(named: name, as: .button) != nil)
            }

            Self.publishCounts(in: run)
            Self.publishScans(in: run, scanning: false)
            try await run.settled("the work to end")
            for name in Self.workButtons {
                #expect(try run.element(named: name, as: .button) == nil)
            }
        }
    }

    @Test("A popover closes as its work ends")
    func aPopoverClosesAsItsWorkEnds() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                Self.publishCounts(in: run, imports: 1)
                try await run.settled("the import to start")
                try run.press("Importing\u{2026}")
                _ = try await run.layerControl(
                    named: "Cancel all",
                    "the imports' popover to open"
                )

                Self.publishCounts(in: run)
                try await run.settled("the popover to close") {
                    run.popover == nil
                }
            }
        }
    }

    @Test("Cancel all on running imports sends one call")
    func cancelOnRunningImportsSendsOneCall() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                Self.publishCounts(in: run, imports: 2)
                try await run.settled("the imports to start")

                var over = try await run.overBudget(
                    .importList(.openImportsPopover)
                ) {
                    try run.press("Importing\u{2026}")
                }
                let cancel = try await run.layerControl(
                    named: "Cancel all",
                    "the imports' popover to open"
                )
                #expect(
                    try run.layerWords(in: cancel.window)
                        == ["Importing\u{2026}", "2", "Cancel all"]
                )

                over += try await run.overBudget(.importList(.cancelImports)) {
                    try run.press(cancel)
                }

                #expect(run.calls("import.cancelAllImports") == [""])
                #expect(run.popover == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Tab follows the order the buttons stand in while macOS's Keyboard
    /// navigation setting is on, which a test can turn on only in a hosted
    /// window.
    @Test("The buttons are named and reached in order")
    func theButtonsAreNamedAndReachedInOrder() async throws {
        try await ImportListFixture.open { run in
            try await Self.startAllWork(in: run)
            let buttons =
                Self.workButtons + ["Sorting, filtering and watched folders"]

            let row =
                try AccessibilityTree.read(
                    of: run.window,
                    subject: "the filter row"
                )
                .nodes
                .filter { node in node.names.contains(where: buttons.contains) }

            #expect(
                row.compactMap { $0.names.first(where: buttons.contains) }
                    == buttons
            )
            #expect(row.map(\.x) == row.map(\.x).sorted())
        }
    }

    @Test("The identifying popover goes to a row and cancels")
    func theIdentifyingPopoverGoesToARowAndCancels() async throws {
        let prepare = Self.identifying(
            ImportListFixture.key(for: "Release 02")
        )
        try await ImportListFixture.open(prepare: prepare) { run in
            try await run.withKeyFocus {
                Self.publishCounts(in: run, identified: 4, admitted: 10)
                try await run.settled("the identification to start")

                var over = try await run.overBudget(
                    .importList(.openIdentifyingPopover)
                ) {
                    try run.press("Identifying")
                }
                let row = try await run.layerControl(
                    containing: "4 of 10",
                    "the identifying popover to open"
                )

                over += try await run.overBudget(.importList(.goToIdentifying))
                {
                    try run.press(row)
                }
                #expect(
                    run.calls("importList.firstIdentifyingCandidate")
                        == ["\(BridgeImportListOrder.newestFirst)"]
                )
                #expect(try ImportListFixture.table(in: run).selectedRow == 1)

                Self.publishCounts(in: run, identified: 5, admitted: 10)
                _ = try await run.layerControl(
                    containing: "5 of 10",
                    "the popover to follow the count"
                )

                let cancel = try await run.layerControl(
                    named: "Cancel all",
                    "the popover to offer to cancel"
                )
                over += try await run.overBudget(
                    .importList(.cancelIdentification)
                ) {
                    try run.press(cancel)
                }
                #expect(run.calls("import.cancelAllIdentification") == [""])
                #expect(run.popover == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The scan popover lists each folder with its count")
    func theScanPopoverListsEachFolderWithItsCount() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                Self.publishScans(in: run, scanning: true)
                try await run.settled("the scan to start")

                let over = try await run.overBudget(
                    .importList(.openScansPopover)
                ) {
                    try run.press(
                        localizedCoreString("ui.import.scan.activity")
                    )
                }
                let popover = try await run.openPopover()
                // A folder the scan has not listed shows its name alone.
                #expect(try run.layerWords(in: popover) == ["Imports"])

                Self.publishCount(in: run, read: 3, listed: 12)
                try await run.settled("the popover to follow the count")
                #expect(
                    try run.layerWords(in: popover)
                        == ["Imports", Self.folders(3, of: 12)]
                )

                Self.publishCount(in: run, read: 4, listed: 12)
                try await run.settled("the popover to follow the next count")
                #expect(
                    try run.layerWords(in: popover)
                        == ["Imports", Self.folders(4, of: 12)]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Have core answer `key` as the first release being identified, and
    /// answer the reads that selecting it makes.
    private static func identifying(_ key: Data) -> (FakeImport) -> Void {
        { fake in
            fake.list.firstIdentifying.change { $0 = key }
            fake.list.selectionSummary.change {
                $0 = { selected in
                    .init(
                        count: 1,
                        single: .candidate(key: selected[0]),
                        offers: []
                    )
                }
            }
            fake.candidates.deliver(
                FakeImportCandidates.Candidate(
                    MappingFixtures.reads(
                        mapping: nil,
                        candidateKey: key,
                        folderName: "Release 02"
                    )
                ),
                for: key
            )
        }
    }

    /// The popover's words for `read` of the `listed` folders in the watched
    /// folder.
    private static func folders(_ read: Int, of listed: Int) -> String {
        localizedCoreString("ui.import.scan.folders", read, listed)
    }

    /// Publish that the scan of each watched folder has read `read` of the
    /// `listed` folders in it.
    private static func publishCount(
        in run: HarnessWindow,
        read: UInt32,
        listed: UInt32
    ) {
        let fake = run.handle.fakeImport
        for status in fake.folders.value.statuses {
            fake.publishFolderScanCount(
                BridgeFolderScanCount(
                    read: read,
                    listed: listed,
                    share: Double(read) / Double(listed)
                ),
                for: status.folder.path
            )
        }
    }

    /// Have the fake identify, import and scan, and wait for the screen to
    /// show it.
    private static func startAllWork(in run: HarnessWindow) async throws {
        publishCounts(in: run, identified: 1, admitted: 3, imports: 2)
        publishScans(in: run, scanning: true)
        try await run.settled("the work to start")
    }

    private static func publishCounts(
        in run: HarnessWindow,
        identified: UInt32 = 0,
        admitted: UInt32 = 0,
        imports: UInt32 = 0
    ) {
        run.handle.fakeImport.publishCounts(
            BridgeImportCounts(
                identified: identified,
                admitted: admitted,
                identifiedFraction: admitted == 0
                    ? 0 : Double(identified) / Double(admitted),
                importsInFlight: imports
            )
        )
    }

    /// Publish whether bae scans the watched folder.
    private static func publishScans(
        in run: HarnessWindow,
        scanning: Bool
    ) {
        var scans = run.handle.fakeImport.folders.value
        scans.scanning = scanning
        run.handle.fakeImport.publishScans(
            scans,
            scanning: scanning
                ? scans.statuses.map {
                    BridgeScanningFolder(folder: $0.folder)
                }
                : []
        )
    }
}

/// What a refused Cancel all of the imports says.
extension ImportListControlsTests {
    @Test("A refused Cancel all of the imports says why")
    func aRefusedCancelOfTheImportsIsTold() async throws {
        let cause = "The cancel could not be written"
        let prepare: (FakeImport) -> Void = { fake in
            fake.cancelAllImportsFailure.change {
                $0 = .Diagnostic(category: .database, detail: cause)
            }
        }
        try await ImportListFixture.open(prepare: prepare) { run in
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                Self.publishCounts(in: run, imports: 2)
                try await run.settled("the imports to start")
                try run.press("Importing\u{2026}")
                let cancel = try await run.layerControl(
                    named: "Cancel all",
                    "the imports' popover to open"
                )

                try run.press(cancel)
                try await run.settled("the refusal to show") {
                    run.window.attachedSheet != nil
                }

                #expect(run.calls("import.cancelAllImports") == [""])
                try await run.closeAlert(saying: cause)
            }
        }
    }
}

/// The popovers' counts as they change.
extension ImportListControlsTests {
    @Test(
        "The identifying popover keeps its count's width as it gains a digit"
    )
    func theIdentifyingPopoverKeepsItsCountsWidthAsItGainsADigit()
        async throws
    {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                Self.publishCounts(in: run, identified: 9, admitted: 130)
                try await run.settled("the identification to start")
                try run.press("Identifying")
                let row = try await run.layerControl(
                    containing: "9 of 130",
                    "the identifying popover to open"
                )
                // The bar fills the room that the count leaves it.
                let oneDigit = try Self.barWidths(in: row.window)

                for identified: UInt32 in [10, 100] {
                    Self.publishCounts(
                        in: run,
                        identified: identified,
                        admitted: 130
                    )
                    _ = try await run.layerControl(
                        containing: "\(identified) of 130",
                        "the popover to follow the count"
                    )
                    try await run.settled()
                    #expect(try Self.barWidths(in: row.window) == oneDigit)
                }
            }
        }
    }

    @Test("The scan popover keeps its count's width as folders are read")
    func theScanPopoverKeepsItsCountsWidthAsFoldersAreRead() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                Self.publishScans(in: run, scanning: true)
                try await run.settled("the scan to start")
                try run.press(localizedCoreString("ui.import.scan.activity"))
                let popover = try await run.openPopover()

                Self.publishCount(in: run, read: 9, listed: 1000)
                try await run.settled("the popover to follow the count")
                #expect(
                    try run.layerWords(in: popover)
                        == ["Imports", Self.folders(9, of: 1000)]
                )
                let oneDigit = try Self.countWidths(in: popover)

                Self.publishCount(in: run, read: 100, listed: 1000)
                try await run.settled("the popover to follow the next count")
                #expect(
                    try run.layerWords(in: popover)
                        == ["Imports", Self.folders(100, of: 1000)]
                )
                #expect(try Self.countWidths(in: popover) == oneDigit)
            }
        }
    }

    /// The width of each scanning folder's count that `window` shows.
    private static func countWidths(in window: NSWindow) throws -> [CGFloat] {
        let content = try #require(window.contentView)
        let widths = SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? ScanCountNSView }
            .filter { !$0.isHiddenOrHasHiddenAncestor }
            .map(\.frame.width)
        try #require(!widths.isEmpty, "the window shows no folder count")
        return widths
    }

    /// The width of each progress bar that `window` shows.
    private static func barWidths(in window: NSWindow) throws -> [CGFloat] {
        let content = try #require(window.contentView)
        let widths = SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? ProgressTrackNSView }
            .filter { !$0.isHiddenOrHasHiddenAncestor }
            .map(\.frame.width)
        try #require(!widths.isEmpty, "the window shows no progress bar")
        return widths
    }
}
