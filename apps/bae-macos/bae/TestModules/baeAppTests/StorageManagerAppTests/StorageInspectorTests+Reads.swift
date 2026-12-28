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

/// What the inspector shows when a read of the selected file fails, and what
/// becomes of the selected file when its release is gone.
extension StorageInspectorTests {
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
}
