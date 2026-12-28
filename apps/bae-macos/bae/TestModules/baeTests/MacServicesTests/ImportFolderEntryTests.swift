import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing
import UniformTypeIdentifiers

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

private struct ReadRefused: Error {}

@MainActor
@Suite("Taking in a chosen folder")
struct ImportFolderEntryTests {
    private func folder() throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString)
            .appendingPathComponent("Album")
        try FileManager.default.createDirectory(
            at: url,
            withIntermediateDirectories: true
        )
        return url
    }

    @Test("a chosen folder goes to the import tab before core answers")
    func aFolderGoesToImportAtOnce() async throws {
        let uiStore = UiStore()
        let entry = ImportFolderEntry(
            importer: Importer(addWatchedFolder: { _ in }),
            uiStore: uiStore
        )

        let task = entry.take(try folder())
        #expect(uiStore.activeSection == .importing)
        await task?.value
        #expect(uiStore.activeSection == .importing)
        #expect(uiStore.lastError == nil)
    }

    @Test("a failed add is reported")
    func failureIsReported() async throws {
        let uiStore = UiStore()
        let entry = ImportFolderEntry(
            importer: Importer(addWatchedFolder: { _ in throw ReadRefused() }),
            uiStore: uiStore
        )

        await entry.take(try folder())?.value

        #expect(uiStore.lastError != nil)
    }

    @Test("an add that overlaps a watched folder shows both folders")
    func anOverlapShowsBothFolders() async throws {
        let detail =
            "watched folders cannot overlap: /Music/Album conflicts with /Music"
        let refusal = BridgeError.Diagnostic(
            category: .watchedFolderOverlap,
            detail: detail
        )
        let uiStore = UiStore()
        let entry = ImportFolderEntry(
            importer: Importer(addWatchedFolder: { _ in throw refusal }),
            uiStore: uiStore
        )

        await entry.take(try folder())?.value

        let shown = try #require(uiStore.lastError)
        #expect(shown.line.contains(try #require(refusal.localizedLine)))
        #expect(shown.detail == detail)
    }

    @Test("a file is refused before anything is added")
    func aFileIsRefused() throws {
        let file = try folder().appendingPathComponent("01 Track.flac")
        FileManager.default.createFile(atPath: file.path, contents: Data())
        let uiStore = UiStore()
        let entry = ImportFolderEntry(
            importer: Importer(addWatchedFolder: { _ in
                Issue.record("a file is never added")
            }),
            uiStore: uiStore
        )

        #expect(entry.take(file) == nil)
        #expect(uiStore.lastError != nil)
        #expect(uiStore.activeSection == .library)
    }

    /// Takes the folder at `url`, which can't be read: nothing is added, and
    /// the alert says `why` in plain words, with the system's error for `code`
    /// as its details.
    private func takeUnread(_ url: URL, why: String, code: Int32) throws {
        let uiStore = UiStore()
        let entry = ImportFolderEntry(
            importer: Importer(addWatchedFolder: { _ in
                Issue.record("a folder that can't be read is never added")
            }),
            uiStore: uiStore
        )

        #expect(entry.take(url) == nil)

        let shown = try #require(uiStore.lastError)
        #expect(shown.line == "Could not add folder: \(why)")
        #expect(shown.detail == String(cString: strerror(code)))
        #expect(uiStore.activeSection == .library)
    }

    @Test("a folder that is gone says so")
    func aFolderThatIsGoneSaysSo() throws {
        let gone = try folder().appendingPathComponent("Gone")
        try takeUnread(
            gone,
            why: "The folder is no longer there.",
            code: ENOENT
        )
    }

    @Test("a folder that cannot be read says so")
    func aFolderThatCannotBeReadSaysSo() throws {
        let file = try folder().appendingPathComponent("notes.txt")
        FileManager.default.createFile(atPath: file.path, contents: Data())
        try takeUnread(
            file.appendingPathComponent("Album"),
            why: "bae could not read this folder.",
            code: ENOTDIR
        )
    }

    @Test("every folder of a drop is taken in")
    func everyDroppedFolderIsTakenIn() async throws {
        let folders = [try folder(), try folder()]
        let added = CallLog<Data>()
        let entry = ImportFolderEntry(
            importer: Importer(addWatchedFolder: { added.record($0) }),
            uiStore: UiStore()
        )
        let providers = folders.map {
            NSItemProvider(
                item: $0.dataRepresentation as NSData,
                typeIdentifier: UTType.fileURL.identifier
            )
        }

        #expect(entry.take(dropped: providers))
        try await Wait.until { added.all.count == folders.count }
        #expect(Set(added.all) == Set(folders.map(\.pathBytes)))
    }

    /// The completion of a provider's load, which the provider waits for.
    private typealias Answer = @Sendable (Data?, (any Error)?) -> Void

    /// A dropped file URL whose load answers when the test calls the
    /// completion that `loads` gives.
    private func heldDrop() -> (
        provider: NSItemProvider, loads: AsyncStream<Answer>
    ) {
        let (loads, asked) = AsyncStream.makeStream(of: Answer.self)
        let provider = NSItemProvider()
        provider.registerDataRepresentation(
            forTypeIdentifier: UTType.fileURL.identifier,
            visibility: .all
        ) { answer in
            asked.yield(answer)
            return nil
        }
        return (provider, loads)
    }

    @Test("a drop counts as work until its folder is added")
    func aDropCountsWhileItLoads() async throws {
        let url = try folder()
        let unanswered = UnansweredCount()
        let added = CallLog<Data>()
        let entry = ImportFolderEntry(
            importer: Importer(
                counting: unanswered,
                addWatchedFolder: { added.record($0) }
            ),
            uiStore: UiStore()
        )
        let drop = heldDrop()

        #expect(entry.take(dropped: [drop.provider]))
        var loads = drop.loads.makeAsyncIterator()
        let answer = try #require(await loads.next())
        #expect(unanswered.value == 1)
        #expect(added.all == [])

        answer(url.dataRepresentation, nil)
        try await Wait.until { unanswered.value == 0 }
        #expect(added.all == [url.pathBytes])
    }

    @Test("a dropped item that fails to load says so, with why")
    func aFailedLoadSaysWhy() async throws {
        let unanswered = UnansweredCount()
        let uiStore = UiStore()
        let entry = ImportFolderEntry(
            importer: Importer(
                counting: unanswered,
                addWatchedFolder: { _ in
                    Issue.record("an item that did not load is never added")
                }
            ),
            uiStore: uiStore
        )
        let drop = heldDrop()

        #expect(entry.take(dropped: [drop.provider]))
        var loads = drop.loads.makeAsyncIterator()
        let answer = try #require(await loads.next())
        answer(nil, NSError(domain: "fm.bae.refused-load", code: 7))
        try await Wait.until { unanswered.value == 0 }

        let shown = try #require(uiStore.lastError)
        #expect(shown.line == "Could not read dropped item")
        let detail = try #require(shown.detail)
        #expect(detail.contains("fm.bae.refused-load"), "\(detail)")
    }
}
