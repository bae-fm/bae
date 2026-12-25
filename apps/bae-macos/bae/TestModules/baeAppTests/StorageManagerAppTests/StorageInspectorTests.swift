import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person picks files in the Storage manager's inspector. Spec §9.2: a
/// click selects a file and shows its details under the file list, which keeps
/// the selected file's row in view.
@MainActor
@Suite("Selecting a file in the storage inspector", .serialized)
struct StorageInspectorTests {
    @Test("Clicking the lowest file the list shows keeps its row in view")
    func detailsKeepAPressedRowInView() async throws {
        let release = StorageManagerFixture.local
        let files = (1...40).map(Self.file)
        try await StorageManagerFixture.open(files: [release.id: files]) {
            run,
            table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the inspector to list the files") {
                    try run.nodes()
                        .contains {
                            run.isRow($0, titled: files[0].originalFilename)
                        }
                }
                let low = try Self.lowestShownRow(of: files, in: run)

                let over = try await run.overBudget(
                    .storageManager(.selectFile),
                    settling: "the file's details to show",
                    until: {
                        try run.element(
                            named: "Close file details",
                            as: .button
                        ) != nil
                    }
                ) {
                    try run.click(at: low.point)
                }

                #expect(run.calls("storageFile.setId").last == low.file.id)
                let shown = try #require(
                    try Self.frames(of: low.file, in: run),
                    "the list shows no row of \(low.file.originalFilename)"
                )
                #expect(shown.list.contains(shown.row))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// The `number`th file of a release with more files than the window shows.
    private static func file(_ number: Int) -> BridgeFile {
        let name = String(format: "%02d Track.flac", number)
        return BridgeFile(
            id: "file-\(number)",
            originalFilename: name,
            name: name,
            folder: nil,
            kind: .audio(format: "FLAC"),
            fileSize: 34_000_000,
            contentType: "audio/flac",
            isImage: false,
            audioFormat: nil
        )
    }

    /// The frames of the row of `file` and of the list that scrolls it, in
    /// points from the window's top left; `nil` while the tree lists no row of
    /// the file.
    private static func frames(of file: BridgeFile, in run: HarnessWindow)
        throws -> (row: CGRect, list: CGRect)?
    {
        let nodes = try run.nodes()
        guard
            let row = nodes.first(where: {
                run.isRow($0, titled: file.originalFilename)
            })
        else { return nil }
        var holder = row.parent
        while let index = holder, nodes[index].role != "AXScrollArea" {
            holder = nodes[index].parent
        }
        let list = try #require(holder, "no scroll area holds the file's row")
        return (run.frame(of: row), run.frame(of: nodes[list]))
    }

    /// The file of the lowest row the list shows, where its details open, and
    /// the middle of the part of the row that shows.
    private static func lowestShownRow(
        of files: [BridgeFile],
        in run: HarnessWindow
    ) throws -> (file: BridgeFile, point: CGPoint) {
        let shown = try files.compactMap { file in
            try frames(of: file, in: run)
                .flatMap { row, list in
                    row.minY < list.maxY ? (file, row, list) : nil
                }
        }
        let (file, row, list) = try #require(
            shown.last,
            "the list shows no file row: \(run.shownWords())"
        )
        let bottom = min(row.maxY, list.maxY)
        return (file, CGPoint(x: row.midX, y: (row.minY + bottom) / 2))
    }
}
