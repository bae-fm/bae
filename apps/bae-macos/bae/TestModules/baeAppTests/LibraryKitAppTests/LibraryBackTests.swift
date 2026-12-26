import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import PageHeading
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Back button of the Library's heading, in a window that shows the
/// heading alone.
///
/// Spec, §2.3, *Navigation*: Back is named for where it goes.
@MainActor
@Suite("Back in the Library's heading")
struct LibraryBackTests {
    private static let personRead = "personHead.setId"
    private static let artist = FakePeopleState.personId("Artist")
    private static let first = FakePeopleState.personId("Composer 01")
    private static let second = FakePeopleState.personId("Composer 02")

    /// The read of an album's title.
    private static let albumRead = "AlbumHeadSubscription"

    private static func holdAlbumTitle(_ app: FakeApp) {
        app.line.hold(read: albumRead)
    }

    private func open(
        prepare: (FakeApp) -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        let album = FakeAlbumPage.album(number: 1, tracks: 1)
        try await HarnessWindow.open(
            handle: FakeAppHandle(
                albumRows: [album.appearance],
                albumPages: [album],
                people: .runLibrary(albums: [album])
            ),
            prepare: prepare,
            screen: {
                MacLibraryHeadingContainer(
                    controls: AnyView(EmptyView()),
                    scrolls: LibraryPageScrolls()
                )
            },
            body
        )
    }

    private func backNames(_ run: HarnessWindow) -> [String] {
        run.buttonNames().filter { $0.hasPrefix("Back") }
    }

    private func pressBack(_ run: HarnessWindow) throws {
        try run.pressElement { $0.hasPrefix("Back") }
    }

    @Test(
        "Back from a person picked beside the list names the view and reads nothing"
    )
    func backBesideAListNamesTheViewAndReadsNothing() async throws {
        try await open { run in
            run.target.uiStore.setLibraryBrowserMode(.artists)
            run.session.selectArtist(Self.artist)
            try await run.settled()
            #expect(backNames(run) == ["Back to Artists"])

            try await run.interact(.goBackToArtistList) {
                try pressBack(run)
            } check: {
                #expect(run.session.selectedArtistId == nil)
                #expect(backNames(run).isEmpty)
            }
            #expect(run.calls(Self.personRead).isEmpty)
        }
    }

    @Test("Back from a section's whole list names the person")
    func backToAPersonsPageFromASectionReadsThePersonsName() async throws {
        try await open { run in
            run.target.uiStore.openPerson(Self.artist)
            run.session.openSeeAll(
                PersonSeeAll(personId: Self.artist, section: .albums)
            )
            try await run.settled()

            #expect(backNames(run) == ["Back to Artist"])
            #expect(run.calls(Self.personRead) == [Self.artist])
        }
    }

    @Test("Back over a page keeps one read open, of the page it goes to")
    func backOverAPageMovesOneReadFromPageToPage() async throws {
        try await open { run in
            let uiStore = run.target.uiStore
            @MainActor
            func openPersonReads() -> Int {
                run.app.line.openReads
                    .count {
                        $0.subscription.name == "PersonHeadSubscription"
                    }
            }
            uiStore.openPerson(Self.artist)
            uiStore.openPerson(Self.first)
            try await run.settled()
            #expect(run.calls(Self.personRead) == [Self.artist])

            run.window.setContentSize(NSSize(width: 700, height: 500))
            try await run.settled()
            uiStore.openPerson(Self.second)
            try await run.settled()
            #expect(run.calls(Self.personRead) == [Self.artist, Self.first])
            #expect(openPersonReads() == 1)

            let over = try await run.overBudget(
                .goBackInTheHeadingToAPage,
                settling: "the page before to show",
                until: { uiStore.libraryPages.count == 2 }
            ) {
                try pressBack(run)
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(backNames(run) == ["Back to Artist"])
            #expect(
                run.calls(Self.personRead) == [
                    Self.artist, Self.first, Self.artist,
                ]
            )
            #expect(openPersonReads() == 1)
        }
    }

    @Test("Back over an album says Back to with its title once core answers")
    func backOverAnAlbumNamesItOnceRead() async throws {
        try await open(prepare: Self.holdAlbumTitle) { run in
            run.target.uiStore.selectAlbum("album-1")
            run.target.uiStore.openPerson(Self.artist)
            try await run.settled()
            #expect(backNames(run) == ["Back"])

            #expect(run.app.line.handOn(read: Self.albumRead))
            try await run.settled()
            #expect(backNames(run) == ["Back to Album 01"])
        }
    }

    @Test(
        "A failed read of the title shows in the alert, and the button says Back and goes back"
    )
    func aFailedTitleReadIsReportedAndBackStillGoesBack() async throws {
        try await open { run in
            let uiStore = run.target.uiStore
            run.handle.fakePeople.workHeadError.change {
                $0 = BridgeError.Diagnostic(
                    category: .internal,
                    detail: "the title read failed"
                )
            }
            // The error alert shows in the window the app takes for its main
            // one.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                uiStore.openWork("work-1")
                uiStore.openPerson(Self.artist)
                try await run.settled("the alert to show") {
                    run.questionPanel != nil
                }
                let error = try #require(uiStore.alert.errors.first?.error)
                #expect(error.detail == "the title read failed")
                try await run.closeAlert(saying: error.line)
            }
            #expect(backNames(run) == ["Back"])

            let over = try await run.overBudget(
                .goBackFromPersonPage,
                settling: "the work's page to show",
                until: { uiStore.libraryPages == [.work("work-1")] }
            ) {
                try pressBack(run)
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
