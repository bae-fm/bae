import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport

/// What a person's page shows as its reads answer and change, in a window of
/// the test's own over a fake core (`FakePeopleState.runLibrary`).
@MainActor
@Suite("A person's page as its reads change")
struct PersonPageReadTests {
    @Test("A late answer for the person the page left shows nothing")
    func aLateHeadOfThePersonBeforeShowsNothing() async throws {
        // The pages' names differ from the list's rows.
        let handle = PeopleWindow.handle { people in
            people.persons[1].head.name = "First Name"
            people.persons[2].head.name = "Second Name"
        }
        try await PeopleWindow.open(.composers, handle: handle) { run in
            let read = "PersonHeadSubscription"
            run.app.line.hold(read: read)
            try run.press("Composer 01")
            try await run.settled("core to be asked for Composer 01")
            try run.press("Composer 02")
            try await run.settled("core to be asked for Composer 02")

            run.app.line.release(call: read)
            try await run.settled("the page of Composer 02 to show") {
                try run.lists("Second Name")
            }

            #expect(
                try !run.lists("First Name"),
                "the window shows \(run.shownWords())"
            )
        }
    }

    @Test("A section whose list counts no rows draws none and reads it once")
    func aSectionThatCountsNothingReadsItsListOnce() async throws {
        try await PeopleWindow.open(.artists, handle: Self.worksHandle()) {
            run in
            try await run.pickPerson("Artist", showing: "Works")

            run.handle.fakePeople.publishPersonWorks(
                [],
                shown: 0,
                personId: Self.artist
            )
            try await run.settled("the rows to go") {
                try !run.listsHeading("Work Title 0")
            }

            #expect(try run.listsHeading("Works"))
            #expect(
                run.calls("people.subscribePersonListingCount").count == 1
            )
            run.handle.fakePeople.publishSections([], for: Self.artist)
            try await run.settled("the section to go") {
                try !run.listsHeading("Works")
            }
        }
    }

    @Test("A section the person no longer has ends its list and its failures")
    func aSectionThatLeftEndsItsList() async throws {
        try await PeopleWindow.open(.artists, handle: Self.worksHandle()) {
            run in
            try await run.pickPerson("Artist", showing: "Works")

            run.handle.fakePeople.publishSections([], for: Self.artist)
            try await run.settled("the section to go") {
                try !run.listsHeading("Works")
            }
            run.handle.fakePeople.failPersonSection(
                .works,
                personId: Self.artist,
                with: Self.failedRead
            )
            try await run.settled()

            #expect(run.questionPanel == nil)
            #expect(
                !run.app.line.openReads.contains {
                    $0.subscription.name
                        == "PersonListingViewSubscription"
                }
            )
        }
    }

    @Test("Each failed read after a section's rows show shows an alert")
    func eachFailureAfterTheRowsShows() async throws {
        let line = try #require(DisplayError(Self.failedRead)).line
        try await PeopleWindow.open(.artists, handle: Self.worksHandle()) {
            run in
            try await run.pickPerson("Artist", showing: "Works")
            try await run.withKeyFocus {
                // The second failure is like the first.
                for _ in 0..<2 {
                    run.handle.fakePeople.failPersonSection(
                        .works,
                        personId: Self.artist,
                        with: Self.failedRead
                    )
                    try await run.settled("the failure to show") {
                        run.questionPanel != nil
                    }
                    try await run.closeAlert(saying: line)
                }
            }
        }
    }

    private static let artist = FakePeopleState.personId("Artist")

    private static let failedRead = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "the read failed"
    )

    /// The fake core where the artist's page has a Works section of eight
    /// works, five of them shown.
    private static func worksHandle() -> FakeAppHandle {
        PeopleWindow.handle { people in
            people.persons[0].sections = [
                BridgeListedSection.ofLibrary(
                    kind: .works,
                    count: 8,
                    shown: 5,
                    most: 5,
                    showsSeeAll: true
                )
            ]
            people.persons[0].works = (0..<8)
                .map { number in
                    let id = "work-\(number)"
                    return BridgePersonWork(
                        id: Int64(number),
                        work: FakeWorkPage.summary(
                            id: id,
                            title: "Work Title \(number)",
                            composer: "Composer Name"
                        ),
                        part: false,
                        pageWorkId: id
                    )
                }
        }
    }
}
