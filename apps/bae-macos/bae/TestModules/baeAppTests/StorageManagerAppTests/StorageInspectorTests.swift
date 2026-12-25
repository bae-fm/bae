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

/// The person picks files in the Storage manager's inspector, and watches and
/// cancels the release's transfers there. Spec §9.2: a click or an up or down
/// arrow selects a file and shows its details under the file list, which keeps
/// the selected file's row in view.
@MainActor
@Suite("The storage inspector", .serialized)
struct StorageInspectorTests {
    @Test("Clicking the lowest file the list shows keeps its row in view")
    func detailsKeepAPressedRowInView() async throws {
        let release = StorageManagerFixture.local
        let files = (1...40).map(Self.file)
        try await StorageManagerFixture.open(files: [release.id: files]) {
            run,
            table in
            try await run.withKeyFocus {
                try await Self.showFiles(files, in: run, table)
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

    @Test("A second click before core answers shows the second file alone")
    func aLateFileAnswerShowsNothing() async throws {
        let release = StorageManagerFixture.local
        let files = (1...2).map(Self.file)
        try await StorageManagerFixture.open(files: [release.id: files]) {
            run,
            table in
            try await run.withKeyFocus {
                try await Self.showFiles(files, in: run, table)
                let over = try await run.overBudget(
                    .storageManager(.selectFileBeforeAnswer),
                    settling: "the second file's details to show",
                    until: {
                        try Self.detailsHeading(in: run) == files[1].name
                    }
                ) {
                    // Nothing is handed on between the clicks, so core has
                    // answered for neither file at the second one.
                    for file in files {
                        try run.click(
                            centerOf: Self.fileRow(
                                file.originalFilename,
                                in: run
                            )
                        )
                        try await Wait.untilIdle(
                            before: ContinuousClock.now.advanced(
                                by: .seconds(5)
                            ),
                            file: #filePath,
                            line: #line
                        ) {
                            run.calls("storageFile.setId").last == file.id
                        }
                    }
                    #expect(
                        run.app.line.handOn(read: "StorageFileSubscription")
                    )
                    try await Wait.untilTaken(
                        window: run.window,
                        fake: run.app.line
                    )
                    #expect(try Self.detailsHeading(in: run) == nil)
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Selects the first release and returns once its inspector lists `files`.
    static func showFiles(
        _ files: [BridgeFile],
        in run: HarnessWindow,
        _ table: StorageTable
    ) async throws {
        try #require(HostedInput.focus(table, in: run.window))
        try HostedInput.click(row: 0, in: table)
        try await run.settled("the inspector to list the files") {
            try run.nodes()
                .contains {
                    run.isRow($0, titled: files[0].originalFilename)
                }
        }
    }

    /// The row of the file named `name`, a file with no mark.
    static func fileRow(_ name: String, in run: HarnessWindow) throws
        -> AccessibilityTree.Node
    {
        try #require(
            run.nodes().first { run.isRow($0, titled: name) },
            "the list shows no row of \(name): \(run.shownWords())"
        )
    }

    /// The name that heads the file details; `nil` while none show.
    static func detailsHeading(in run: HarnessWindow) throws -> String? {
        guard
            let close = try run.element(
                named: "Close file details",
                as: .button
            )
        else { return nil }
        let button = run.frame(of: close)
        return try run.texts()
            .first {
                $0.frame.maxX <= button.minX
                    && abs($0.frame.midY - button.midY) < button.height
            }?
            .text
    }

    /// The inspector of a release whose files are `files` and whose transfers
    /// are `transfers`.
    static func inspector(
        transfers: [BridgeStorageInspectorTransfer] = [],
        files: [BridgeStorageInspectorFile] = []
    ) -> BridgeStorageInspector {
        BridgeStorageInspector(
            transfers: transfers,
            waitingFile: nil,
            hasFiles: true,
            files: files
        )
    }

    /// The `number`th file of a release with more files than the window shows.
    static func file(_ number: Int) -> BridgeFile {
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
    static func frames(of file: BridgeFile, in run: HarnessWindow)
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
    static func lowestShownRow(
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
