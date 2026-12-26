import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport

/// A person's page keeps the row on top of it where it is when rows come
/// above it, in its own section or in a section above.
///
/// Spec, §9.2, *Long lists*.
extension PersonPageInteractionTests {
    @Test("A row in a section above leaves the top row in place")
    func aRowInASectionAboveLeavesTheTopRowInPlace() async throws {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = Self.sections(memberOf: 2)
            people.persons[0].members = [
                .memberOf: Self.members(2, named: "Group"),
                .members: Self.members(30, named: "Member"),
            ]
            people.persons[0].works = Self.works(8)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Member of")
            // Far enough that a Works row is the top row, with the Members
            // section under it on screen.
            let scroll = try Self.pageScroll(in: run)
            try await scroll.wheel(to: 430)
            try await run.settled()
            let top = try run.window.elementFrame("Work 04")
            let person = FakePeopleState.personId("Artist")

            run.handle.fakePeople.publishSections(
                Self.sections(memberOf: 3),
                for: person
            )
            run.handle.fakePeople.publishPersonMembers(
                Self.members(3, named: "Group"),
                of: .memberOf,
                personId: person
            )
            try await run.settled("the group to arrive") {
                scroll.contentView.bounds.minY > 430
            }

            #expect(try run.window.elementFrame("Work 04") == top)
        }
    }

    @Test("A row that arrives above in its section leaves the top row in place")
    func aRowThatArrivesAboveInItsSectionLeavesTheTopRowInPlace()
        async throws
    {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.memberOf, rows: 2),
                Self.section(.works, rows: 30, shown: 8),
                Self.section(.members, rows: 30),
            ]
            people.persons[0].members = [
                .memberOf: Self.members(2, named: "Group"),
                .members: Self.members(30, named: "Member"),
            ]
            people.persons[0].works = Self.works(30)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Member of")
            let scroll = try Self.pageScroll(in: run)
            try await scroll.wheel(to: 430)
            try await run.settled()
            let top = try run.window.elementFrame("Work 04")

            run.handle.fakePeople.publishPersonWorks(
                [Self.work(31, title: "Added Work")] + Self.works(30),
                personId: FakePeopleState.personId("Artist")
            )
            try await run.settled("the work to arrive") {
                scroll.contentView.bounds.minY > 430
            }

            #expect(try run.window.elementFrame("Work 04") == top)
        }
    }

    /// Core moves a list's window with the row that the screen keeps, past
    /// the rows a section's preview shows.
    @Test("A section's preview tells core to keep no row")
    func aSectionsPreviewTellsCoreToKeepNoRow() async throws {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = Self.sections(memberOf: 2)
            people.persons[0].members = [
                .memberOf: Self.members(2, named: "Group"),
                .members: Self.members(30, named: "Member"),
            ]
            people.persons[0].works = Self.works(8)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Member of")
            let scroll = try Self.pageScroll(in: run)
            try await scroll.wheel(to: 430)
            try await run.settled()

            let reports =
                run.calls("people.subscribeListView")
                + run.calls("peopleList.setVisible")
            #expect(!reports.isEmpty)
            #expect(!reports.contains { $0.hasSuffix(", keeps") })
        }
    }

    @Test(
        "A row that arrives first leaves the header at the top of the page in place"
    )
    func theHeaderAtTheTopStaysAsARowArrives() async throws {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = Self.sections(memberOf: 2)
            people.persons[0].members = [
                .memberOf: Self.members(2, named: "Group"),
                .members: Self.members(30, named: "Member"),
            ]
            people.persons[0].works = Self.works(8)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Member of")
            try await run.settled()
            let scroll = try Self.pageScroll(in: run)
            let top = scroll.contentView.bounds.minY
            let first = try run.window.elementFrame("Group 01")

            let person = FakePeopleState.personId("Artist")
            run.handle.fakePeople.publishSections(
                Self.sections(memberOf: 3),
                for: person
            )
            run.handle.fakePeople.publishPersonMembers(
                [Self.members(1, named: "Added")[0]]
                    + Self.members(2, named: "Group"),
                of: .memberOf,
                personId: person
            )
            try await run.settled("the group to arrive") {
                try run.window.elementFrame("Added 01") == first
            }

            #expect(scroll.contentView.bounds.minY == top)
        }
    }

    @Test(
        "A row that arrives first in the section at the top shows under its heading"
    )
    func aRowThatArrivesFirstShowsUnderTheHeadingAtTheTop() async throws {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = Self.sections(memberOf: 2)
            people.persons[0].members = [
                .memberOf: Self.members(2, named: "Group"),
                .members: Self.members(30, named: "Member"),
            ]
            people.persons[0].works = Self.works(8)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Member of")
            let scroll = try Self.pageScroll(in: run)
            // The Works heading is at the top of the page, over its first row.
            try await scroll.wheel(to: 300)
            try await run.settled()
            let first = try run.window.elementFrame("Work 01")
            let person = FakePeopleState.personId("Artist")

            run.handle.fakePeople.publishSections(
                [
                    Self.section(.memberOf, rows: 2),
                    Self.section(.works, rows: 9),
                    Self.section(.members, rows: 30),
                ],
                for: person
            )
            run.handle.fakePeople.publishPersonWorks(
                [Self.work(9, title: "Added Work")] + Self.works(8),
                personId: person
            )
            try await run.settled("the work to show under the heading") {
                try run.window.elementFrame("Added Work") == first
            }

            #expect(scroll.contentView.bounds.minY == 300)
        }
    }

    /// Member of with `memberOf` rows, over eight works, over thirty members.
    private static func sections(memberOf: UInt32) -> [BridgePersonSection] {
        [
            section(.memberOf, rows: memberOf),
            section(.works, rows: 8),
            section(.members, rows: 30),
        ]
    }

    private static func section(
        _ kind: BridgePersonSectionKind,
        rows: UInt32,
        shown: UInt32? = nil
    ) -> BridgePersonSection {
        BridgePersonSection(
            kind: kind,
            count: UInt64(rows),
            shown: UInt64(shown ?? rows),
            showsSeeAll: shown != nil
        )
    }

    private static func members(_ count: Int, named name: String)
        -> [BridgePersonMember]
    {
        (1...count)
            .map { index in
                BridgePersonMember(
                    personId: "person-\(name)-\(index)",
                    name: String(format: "\(name) %02d", index),
                    picture: nil,
                    instruments: []
                )
            }
    }

    private static func works(_ count: Int) -> [BridgePersonWork] {
        (1...count)
            .map { index in
                work(index, title: String(format: "Work %02d", index))
            }
    }

    private static func work(_ id: Int, title: String) -> BridgePersonWork {
        BridgePersonWork(
            id: Int64(id),
            work: BridgeWorkSummary(
                workId: "work-\(id)",
                title: title,
                composerNames: "Artist",
                representativeCover: nil
            ),
            part: false,
            pageWorkId: "work-\(id)"
        )
    }

    /// The page's scroll view, to the right of the artists' list.
    private static func pageScroll(in run: HarnessWindow) throws
        -> NSScrollView
    {
        let content = try #require(run.window.contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSScrollView }
                .max { first, second in
                    first.convert(first.bounds, to: nil).minX
                        < second.convert(second.bounds, to: nil).minX
                }
        )
    }
}
