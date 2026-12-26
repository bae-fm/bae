import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The up and down arrows in the inspector's file list. Spec §9.2: an arrow
/// selects a file and shows its details, and the list keeps that file's row in
/// view.
extension StorageInspectorTests {
    @Test("The down arrow picks the next file and shows its details")
    func aDownArrowPicksTheNextFile() async throws {
        try await Self.pickByArrow(
            .downArrow,
            from: 0,
            to: 1,
            .selectNextFile
        )
    }

    @Test("The up arrow picks the file before and shows its details")
    func anUpArrowPicksTheFileBefore() async throws {
        try await Self.pickByArrow(
            .upArrow,
            from: 1,
            to: 0,
            .selectPreviousFile
        )
    }

    @Test("The arrows scroll the list with the file and stop at the last one")
    func arrowsAtTheEndsAndPastTheShownRowsKeepTheKeys() async throws {
        let release = StorageManagerFixture.local
        let files = (1...40).map(StorageManagerFixture.file)
        try await StorageManagerFixture.open(files: [release.id: files]) {
            run,
            table in
            try await run.withKeyFocus {
                try await Self.showFiles(files, in: run, table)
                try run.click(
                    centerOf: run.fileRow(files[0].originalFilename)
                )
                try await Self.settle(on: files[0], in: run)
                let low = try Self.lowestShownRow(of: files, in: run)
                let place = try #require(files.firstIndex(of: low.file))
                try run.click(at: low.point)
                try await Self.settle(on: low.file, in: run)

                let next = files[place + 1]
                let overScrolling = try await run.overBudget(
                    .storageManager(.arrowPastShownFiles)
                ) {
                    try run.key(.downArrow)
                }
                #expect(
                    try run.detailsHeading()
                        == next.name
                )
                #expect(try Self.shows(next, in: run))
                #expect(
                    overScrolling.isEmpty,
                    "\(overScrolling.joined(separator: "\n"))"
                )

                try run.key(.upArrow)
                try await Self.settle(on: low.file, in: run)
                #expect(try Self.shows(low.file, in: run))

                for file in files[(place + 1)...] {
                    try run.key(.downArrow)
                    try await Self.settle(on: file, in: run)
                }
                let last = try #require(files.last)
                let overAtTheEnd = try await run.overBudget(
                    .storageManager(.arrowAtLastFile)
                ) {
                    try run.key(.downArrow)
                }
                #expect(run.calls("storageFile.setId").last == last.id)
                #expect(
                    try run.detailsHeading()
                        == last.name
                )
                #expect(try Self.shows(last, in: run))
                #expect(
                    try !Self.shows(files[0], in: run),
                    "the list stayed at its start"
                )
                try Self.expectPicked(last, in: run)
                #expect(
                    overAtTheEnd.isEmpty,
                    "\(overAtTheEnd.joined(separator: "\n"))"
                )
            }
        }
    }

    /// Clicks the file at `first` of two files, presses `arrow`, and checks
    /// that the file at `landing` is picked and its details show.
    private static func pickByArrow(
        _ arrow: HostedInput.Key,
        from first: Int,
        to landing: Int,
        _ interaction: StorageManagerInteraction
    ) async throws {
        let release = StorageManagerFixture.local
        let files = (1...2).map(StorageManagerFixture.file)
        try await StorageManagerFixture.open(files: [release.id: files]) {
            run,
            table in
            try await run.withKeyFocus {
                try await showFiles(files, in: run, table)
                try run.click(
                    centerOf: run.fileRow(files[first].originalFilename)
                )
                try await settle(on: files[first], in: run)

                let picked = files[landing]
                let over = try await run.overBudget(
                    .storageManager(interaction)
                ) {
                    try run.key(arrow)
                }

                #expect(
                    try run.detailsHeading()
                        == picked.name
                )
                #expect(run.calls("storageFile.setId").last == picked.id)
                try expectPicked(picked, in: run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Returns once the details of `file` show.
    private static func settle(
        on file: BridgeFile,
        in run: HarnessWindow
    ) async throws {
        try await run.settled("the details of \(file.name) to show") {
            try run.detailsHeading() == file.name
        }
    }

    /// Whether the list shows the whole row of `file`.
    private static func shows(_ file: BridgeFile, in run: HarnessWindow) throws
        -> Bool
    {
        try frames(of: file, in: run).map { $0.list.contains($0.row) } ?? false
    }

    /// Expects `file`'s row to be the one row the window reads as selected.
    private static func expectPicked(
        _ file: BridgeFile,
        in run: HarnessWindow
    ) throws {
        let picked = try run.elements(of: .button)
            .filter { $0.selected == true }
        #expect(picked.count == 1, "\(picked.map(\.names))")
        #expect(
            picked.allSatisfy {
                run.isRow($0, titled: file.originalFilename)
            },
            "\(picked.map(\.names))"
        )
    }
}
