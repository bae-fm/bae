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
@testable import baeStorageTestSupport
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
        let files = (1...40).map(StorageManagerFixture.file)
        try await StorageManagerFixture.open(
            takesKey: false,
            files: [release.id: files]
        ) {
            run,
            table in
            try await Self.showFiles(files, in: run, table)
            let low = try Self.lowestShownRow(of: files, in: run)

            let over = try await run.overBudget(
                .storageManager(.selectFile)
            ) {
                try run.click(at: low.point)
            }

            #expect(
                try run.detailsHeading()
                    == low.file.name
            )
            #expect(run.calls("storageFile.setId").last == low.file.id)
            let shown = try #require(
                try Self.frames(of: low.file, in: run),
                "the list shows no row of \(low.file.originalFilename)"
            )
            #expect(shown.list.contains(shown.row))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A second click before core answers shows the second file alone")
    func aLateFileAnswerShowsNothing() async throws {
        let release = StorageManagerFixture.local
        let files = (1...2).map(StorageManagerFixture.file)
        try await StorageManagerFixture.open(
            takesKey: false,
            files: [release.id: files]
        ) {
            run,
            table in
            try await Self.showFiles(files, in: run, table)
            let rows = try files.map {
                try run.fileRow($0.originalFilename)
            }
            let over = try await run.overBudget(
                .storageManager(.selectFileBeforeAnswer)
            ) {
                // Nothing is handed on between the clicks, so core has
                // answered for neither file at the second one.
                for (file, row) in zip(files, rows) {
                    try run.click(centerOf: row)
                    try await Wait.untilIdle(
                        by: .now.advanced(by: .seconds(5))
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
                // Read inside the count: only the screen between core's
                // two answers shows what the first one draws.
                #expect(
                    try run.detailsHeading() == nil
                )
            }
            #expect(
                try run.detailsHeading()
                    == files[1].name
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A file's details stay until core answers for the next file")
    func theFileDetailsStayUntilTheNextFileAnswers() async throws {
        let release = StorageManagerFixture.local
        let files = (1...40).map(StorageManagerFixture.file)
        try await StorageManagerFixture.open(
            takesKey: false,
            files: [release.id: files]
        ) {
            run,
            table in
            try await Self.showFiles(files, in: run, table)
            try run.click(centerOf: try run.fileRow(files[0].originalFilename))
            try await run.settled("the first file's details") {
                try run.detailsHeading() == files[0].name
            }
            let low = try Self.lowestShownRow(of: files, in: run)
            run.app.line.hold(read: "StorageFileSubscription")
            let over = try await run.overBudget(
                .storageManager(.selectFileWithDetailsOpen)
            ) {
                try run.click(at: low.point)
                try await run.settled("the list to ask for the second file") {
                    run.calls("storageFile.setId").last == low.file.id
                }
                // Read inside the count: only the screen before core's answer
                // shows what the click leaves.
                #expect(try run.detailsHeading() == files[0].name)
                let shown = try #require(
                    try Self.frames(of: low.file, in: run),
                    "the list shows no row of \(low.file.originalFilename)"
                )
                #expect(shown.list.contains(shown.row))
                #expect(
                    run.app.line.handOn(read: "StorageFileSubscription")
                )
            }
            try await run.settled("the second file's details") {
                try run.detailsHeading() == low.file.name
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A file that cannot be read drops the details and says why")
    func aFileThatCannotBeReadDropsTheDetails() async throws {
        let release = StorageManagerFixture.local
        let files = (1...2).map(StorageManagerFixture.file)
        try await StorageManagerFixture.open(
            takesKey: false,
            files: [release.id: files]
        ) {
            run,
            table in
            try await Self.showFiles(files, in: run, table)
            try run.click(centerOf: try run.fileRow(files[0].originalFilename))
            try await run.settled("the first file's details") {
                try run.detailsHeading() == files[0].name
            }
            run.app.handle.fakeTransfers.storage.failFile(
                files[1].id,
                with: StorageManagerFixture.busy
            )
            let row = try run.fileRow(files[1].originalFilename)
            let over = try await run.overBudget(
                .storageManager(.selectUnreadableFile)
            ) {
                try run.click(centerOf: row)
            }

            // The notice under the list ends the error's line with a period.
            try await run.settled("the inspector to say why") {
                try run.lists("\(StorageManagerFixture.busyWords).")
            }
            _ = try run.fileRow(files[0].originalFilename)
            #expect(try run.detailsHeading() == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Retry reads a file again after its read failed")
    func retryReadsAFailedFileAgain() async throws {
        let release = StorageManagerFixture.local
        let files = (1...2).map(StorageManagerFixture.file)
        try await StorageManagerFixture.open(
            takesKey: false,
            files: [release.id: files]
        ) {
            run,
            table in
            try await Self.showFiles(files, in: run, table)
            let storage = run.app.handle.fakeTransfers.storage
            storage.failFile(files[1].id, with: StorageManagerFixture.busy)
            try run.click(centerOf: try run.fileRow(files[1].originalFilename))
            try await run.settled("the inspector to say why") {
                try run.lists("\(StorageManagerFixture.busyWords).")
            }
            storage.failFile(files[1].id, with: nil)

            let over = try await run.overBudget(
                .storageManager(.retryUnreadFile)
            ) {
                try run.press("Retry")
            }

            try await run.settled("the file's details") {
                try run.detailsHeading() == files[1].name
            }
            #expect(try !run.lists("\(StorageManagerFixture.busyWords)."))
            #expect(
                run.calls("storageFile.setId") == [files[1].id, files[1].id]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A release that is gone deselects the file")
    func aReleaseThatIsGoneDeselectsTheFile() async throws {
        let release = StorageManagerFixture.local
        let files = (1...2).map(StorageManagerFixture.file)
        let listed = StorageManagerFixture.inspector(release, files: files)
        try await StorageManagerFixture.open(
            takesKey: false,
            files: [release.id: files]
        ) {
            run,
            table in
            try await Self.showFiles(files, in: run, table)
            try run.click(centerOf: try run.fileRow(files[0].originalFilename))
            try await run.settled("the file's details") {
                try run.detailsHeading() == files[0].name
            }
            let storage = run.app.handle.fakeTransfers.storage

            storage.deliverInspector(nil, of: release.id)
            try await run.settled("the inspector to drop the files") {
                try run.detailsHeading() == nil
            }
            // The release listed again shows no file picked.
            storage.deliverInspector(listed, of: release.id)
            try await run.settled("the inspector to list the files") {
                try run.nodes()
                    .contains {
                        run.isRow($0, titled: files[0].originalFilename)
                    }
            }

            #expect(try run.detailsHeading() == nil)
            #expect(run.calls("storageFile.setId") == [files[0].id])
        }
    }

    @Test("A release that is gone after a failed read deselects the file")
    func aReleaseThatIsGoneAfterAFailedReadDeselectsTheFile() async throws {
        let release = StorageManagerFixture.local
        let files = (1...2).map(StorageManagerFixture.file)
        let listed = StorageManagerFixture.inspector(release, files: files)
        try await StorageManagerFixture.open(
            takesKey: false,
            files: [release.id: files]
        ) {
            run,
            table in
            try await Self.showFiles(files, in: run, table)
            try run.click(centerOf: try run.fileRow(files[0].originalFilename))
            try await run.settled("the file's details") {
                try run.detailsHeading() == files[0].name
            }
            let storage = run.app.handle.fakeTransfers.storage
            storage.failInspector(
                of: release.id,
                with: StorageManagerFixture.busy
            )
            storage.deliverInspector(listed, of: release.id)
            try await run.settled("the inspector to say why") {
                try run.lists(StorageManagerFixture.busyWords)
            }

            storage.failInspector(of: release.id, with: nil)
            storage.deliverInspector(nil, of: release.id)
            try await run.settled("the inspector to drop the failure") {
                try !run.lists(StorageManagerFixture.busyWords)
            }
            storage.deliverInspector(listed, of: release.id)
            try await run.settled("the inspector to list the files") {
                try run.nodes()
                    .contains {
                        run.isRow($0, titled: files[0].originalFilename)
                    }
            }

            #expect(try run.detailsHeading() == nil)
            #expect(run.calls("storageFile.setId") == [files[0].id])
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
