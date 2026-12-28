import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The links of the pages of what the library lacks: the works of a lacked album, the
/// parts of a lacked work, and what the library has gained since a page opened.
extension PersonPageListingTests {
    @Test("A click on a work of an album the library lacks opens its page")
    func aLackedAlbumsWorksOpenTheirPages() async throws {
        try await Self.withLackedAlbum(Self.keptLackedAlbum) { run in
            let uiStore = run.target.uiStore

            let held = try await run.overBudget(
                .personPage(.openHeldWorkFromLackedAlbum),
                settling: "the held work's page to open",
                until: {
                    uiStore.libraryPages.last == .work("work-catalogued")
                }
            ) {
                try run.pressElement(of: .link) { $0 == "Held Work" }
            }
            try run.pressBack()
            try await run.settled("the album's page to show its tracks") {
                try run.listsHeading("Lacked Track")
            }
            let lacked = try await run.overBudget(
                .personPage(.openLackedWorkFromLackedAlbum),
                settling: "the lacked work's page to show its parts",
                until: { (try? run.listsHeading("Lacked Part")) == true }
            ) {
                try run.pressElement(of: .link) { $0 == "Lacked Work" }
            }

            #expect(uiStore.libraryPages.last == .lackedWork("lacked-work"))
            #expect(held.isEmpty, "\(held.joined(separator: "\n"))")
            #expect(lacked.isEmpty, "\(lacked.joined(separator: "\n"))")
        }
    }

    @Test("A click on a part of a work the library lacks opens its page")
    func aLackedWorksPartsOpenTheirPages() async throws {
        try await Self.withLackedWork(Self.keptLackedWork) { run in
            let uiStore = run.target.uiStore

            let held = try await run.overBudget(
                .personPage(.openHeldPart),
                settling: "the held part's page to open",
                until: {
                    uiStore.libraryPages.last == .work("work-catalogued")
                }
            ) {
                try run.pressElement { $0.hasPrefix("Held Part") }
            }
            try run.pressBack()
            try await run.settled("the work's page to show its parts") {
                try run.listsHeading("Lacked Part")
            }
            let lacked = try await run.overBudget(
                .personPage(.openLackedPart),
                settling: "the lacked part's page to open",
                until: {
                    uiStore.libraryPages.last == .lackedWork("lacked-part")
                }
            ) {
                try run.pressElement { $0.hasPrefix("Lacked Part") }
            }

            #expect(held.isEmpty, "\(held.joined(separator: "\n"))")
            #expect(lacked.isEmpty, "\(lacked.joined(separator: "\n"))")
        }
    }

    @Test("An album gained since its lacked page opened opens from that page")
    func aGainedAlbumOpensFromItsLackedPage() async throws {
        var gained = Self.keptLackedAlbum
        gained.heldAlbumId = "album-1"
        try await Self.withLackedAlbum(gained) { run in
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .personPage(.viewGainedAlbum),
                settling: "the library's album to open",
                until: { uiStore.selectedAlbumId == "album-1" }
            ) {
                try run.pressElement(of: .link) { $0 == "View in library" }
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A work gained since its lacked page opened opens from that page")
    func aGainedWorkOpensFromItsLackedPage() async throws {
        var gained = Self.keptLackedWork
        gained.heldWorkId = "work-catalogued"
        try await Self.withLackedWork(gained) { run in
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .personPage(.viewGainedWork),
                settling: "the library's work to open",
                until: {
                    uiStore.libraryPages.last == .work("work-catalogued")
                }
            ) {
                try run.pressElement(of: .link) { $0 == "View in library" }
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Runs `body` on the lacked album's page, which shows `album`, with the
    /// pages of its lacked works.
    private static func withLackedAlbum(
        _ album: BridgeLackedAlbum,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        let handle = handle()
        handle.albumArea?.lackedAlbums
            .change { $0[lackedAlbum.id] = album }
        handle.fakePeople.lackedWorks
            .change { $0["lacked-work"] = keptLackedWork }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try run.pressElement { $0.hasPrefix("Lacked Album") }
            try await run.settled("the album's page to show its tracks") {
                try run.listsHeading("Lacked Track")
            }
            try await body(run)
        }
    }

    /// Runs `body` on the lacked work's page, which shows `work`, with the
    /// page of its lacked part.
    private static func withLackedWork(
        _ work: BridgeLackedWork,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        let handle = handle()
        handle.fakePeople.lackedWorks
            .change {
                $0["lacked-work"] = work
                $0["lacked-part"] = keptLackedWork
            }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try run.pressElement { $0.hasPrefix("Lacked Work") }
            try await run.settled("the work's page to show its parts") {
                try run.listsHeading("Lacked Part")
            }
            try await body(run)
        }
    }
}
