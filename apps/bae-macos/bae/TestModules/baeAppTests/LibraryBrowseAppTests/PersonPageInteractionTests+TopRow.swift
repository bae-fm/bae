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
                shown: 8,
                personId: FakePeopleState.personId("Artist")
            )
            try await run.settled("the work to arrive") {
                scroll.contentView.bounds.minY > 430
            }

            #expect(try run.window.elementFrame("Work 04") == top)
        }
    }

    /// A page of a list that bae stores moves the share of the line above the
    /// sections.
    @Test(
        "Another share as a section below changes leaves the top row in place"
    )
    func anotherShareAsASectionBelowChangesLeavesTheTopRowInPlace()
        async throws
    {
        let works = Self.section(.works, rows: 30, shown: 20)
        let listing = { (share: Double, members: UInt32) in
            BridgePersonListing(
                sections: [
                    works,
                    Self.section(.members, rows: 30, shown: members),
                ],
                notice: .fetching(share: share)
            )
        }
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = listing(0.25, 20).sections
            people.persons[0].members = [
                .members: Self.members(30, named: "Member")
            ]
            people.persons[0].works = Self.works(30)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Works")
            let person = FakePeopleState.personId("Artist")
            run.handle.fakePeople.publishListing(
                listing(0.25, 20),
                for: person
            )
            try await run.settled("the line to show") {
                try run.listsHeading("Fetching more albums and works")
            }
            let scroll = try Self.pageScroll(in: run)
            try await Self.scrollToTop("Work 08", of: scroll, in: run)
            try await run.settled()
            let top = try run.window.elementFrame("Work 08")

            run.handle.fakePeople.publishListing(
                listing(0.5, 10),
                for: person
            )
            try await run.settled()

            #expect(try run.window.elementFrame("Work 08") == top)
        }
    }

    /// The list's answer says where the page ends a Works section, and a part
    /// under one of the first five works moves that end.
    @Test(
        "A part that arrives above the last shown row leaves the top row in place"
    )
    func aPartAboveTheLastShownRowLeavesTheTopRowInPlace() async throws {
        var works = Self.worksWithParts(7)
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.works, rows: 7, shown: 15),
                Self.section(.members, rows: 30),
            ]
            people.persons[0].members = [
                .members: Self.members(30, named: "Member")
            ]
            people.persons[0].works = works
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Works")
            // The last row that the page shows of the section.
            let row = works[14].work.title
            let scroll = try Self.pageScroll(in: run)
            try await Self.scrollToTop(row, of: scroll, in: run)
            try await run.settled()
            let top = try run.window.elementFrame(row)
            let offset = scroll.contentView.bounds.minY

            works.insert(Self.part(3, of: works[0]), at: 3)
            let person = FakePeopleState.personId("Artist")
            run.handle.fakePeople.publishPersonWorks(
                works,
                shown: 16,
                personId: person
            )
            try await run.settled("the part to arrive") {
                scroll.contentView.bounds.minY > offset
            }
            #expect(try run.window.elementFrame(row) == top)

            run.handle.fakePeople.publishSections(
                [
                    Self.section(.works, rows: 7, shown: 16),
                    Self.section(.members, rows: 30),
                ],
                for: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame(row) == top)
        }
    }

    /// A part adds a row and no item, so the list and the sections count the
    /// same works before the sections answer with the row.
    @Test(
        "A part that arrives before its section counts it leaves the top row in place"
    )
    func aPartThatArrivesBeforeItsSectionCountsItLeavesTheTopRowInPlace()
        async throws
    {
        var works = Self.works(3)
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.works, rows: 3),
                Self.section(.members, rows: 30),
            ]
            people.persons[0].members = [
                .members: Self.members(30, named: "Member")
            ]
            people.persons[0].works = works
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Works")
            let scroll = try Self.pageScroll(in: run)
            try await Self.scrollToTop("Work 03", of: scroll, in: run)
            try await run.settled()
            let top = try run.window.elementFrame("Work 03")
            let offset = scroll.contentView.bounds.minY

            works.insert(Self.part(1, of: works[0]), at: 1)
            let person = FakePeopleState.personId("Artist")
            run.handle.fakePeople.publishPersonWorks(
                works,
                shown: 4,
                personId: person
            )
            try await run.settled("the part to arrive") {
                scroll.contentView.bounds.minY > offset
            }
            #expect(try run.window.elementFrame("Work 03") == top)

            // Three works in four rows, all of which the page shows.
            run.handle.fakePeople.publishSections(
                [
                    BridgeListedSection.ofLibrary(
                        kind: .works,
                        count: 3,
                        shown: 4,
                        most: 5,
                        showsSeeAll: false
                    ),
                    Self.section(.members, rows: 30),
                ],
                for: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame("Work 03") == top)
        }
    }

    /// A work that arrives with its parts adds rows to what a section shows of
    /// its first works, and the section's list can hear of it before the
    /// sections do.
    @Test(
        "A work with parts that arrives before its section counts it leaves the top row in place"
    )
    func aWorkWithPartsAheadOfItsSectionCountLeavesTheTopRowInPlace()
        async throws
    {
        let works = Self.worksWithParts(7)
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.works, rows: 7, shown: 15),
                Self.section(.members, rows: 30),
            ]
            people.persons[0].members = [
                .members: Self.members(30, named: "Member")
            ]
            people.persons[0].works = works
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Works")
            let row = works[10].work.title
            let scroll = try Self.pageScroll(in: run)
            try await Self.scrollToTop(row, of: scroll, in: run)
            try await run.settled()
            let top = try run.window.elementFrame(row)
            let offset = scroll.contentView.bounds.minY

            let added = Self.work(8, title: "Added Work")
            let person = FakePeopleState.personId("Artist")
            run.handle.fakePeople.publishPersonWorks(
                [added] + (1...4).map { Self.part($0, of: added) } + works,
                // The first five works: the added one and the four before the
                // fifth, each with its parts.
                shown: 17,
                personId: person
            )
            try await run.settled("the work to arrive") {
                scroll.contentView.bounds.minY > offset
            }
            #expect(try run.window.elementFrame(row) == top)

            run.handle.fakePeople.publishSections(
                [
                    Self.section(.works, rows: 8, shown: 17),
                    Self.section(.members, rows: 30),
                ],
                for: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame(row) == top)
        }
    }

    /// The sections answer apart from a section's list, which can hear of a
    /// new row first.
    @Test(
        "A member that arrives before its section counts it leaves the top row in place"
    )
    func aMemberThatArrivesBeforeItsSectionCountsItLeavesTheTopRowInPlace()
        async throws
    {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.members, rows: 3),
                Self.section(.memberOf, rows: 30),
            ]
            people.persons[0].members = [
                .members: Self.members(3, named: "Member"),
                .memberOf: Self.members(30, named: "Group"),
            ]
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Members")
            let scroll = try Self.pageScroll(in: run)
            try await Self.scrollToTop("Member 03", of: scroll, in: run)
            try await run.settled()
            let top = try run.window.elementFrame("Member 03")
            let offset = scroll.contentView.bounds.minY

            let person = FakePeopleState.personId("Artist")
            run.handle.fakePeople.publishPersonMembers(
                Self.members(1, named: "Added")
                    + Self.members(3, named: "Member"),
                of: .members,
                personId: person
            )
            try await run.settled("the member to arrive") {
                scroll.contentView.bounds.minY > offset
            }
            #expect(try run.window.elementFrame("Member 03") == top)

            run.handle.fakePeople.publishSections(
                [
                    Self.section(.members, rows: 4),
                    Self.section(.memberOf, rows: 30),
                ],
                for: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame("Member 03") == top)
        }
    }

    /// A list's first window can have fewer rows than the page shows of the
    /// section, as the three of a screen that holds no row yet.
    @Test(
        "A first window shorter than its section leaves the section its places"
    )
    func aFirstWindowShorterThanItsSectionLeavesTheSectionItsPlaces()
        async throws
    {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.members, rows: 5),
                Self.section(.memberOf, rows: 30),
            ]
            people.persons[0].members = [
                .memberOf: Self.members(30, named: "Group")
            ]
        }
        let person = FakePeopleState.personId("Artist")
        handle.fakePeople.publishPersonMembers(
            Self.members(3, named: "Member"),
            of: .members,
            personId: person,
            count: 5
        )
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Members")
            try await run.settled()
            let under = try run.window.elementFrame("Group 01")

            run.handle.fakePeople.publishPersonMembers(
                Self.members(5, named: "Member"),
                of: .members,
                personId: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame("Group 01") == under)
        }
    }

    @Test("A member that leaves before the count leaves no blank row")
    func aMemberThatLeavesBeforeTheCountLeavesNoBlankRow() async throws {
        let handle = Self.membersOverGroups(3)
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Members")
            try await run.settled()
            let before = try run.window.elementFrame("Group 01")
            let row =
                try run.window.elementFrame("Member 02").minY
                - run.window.elementFrame("Member 01").minY
            let person = FakePeopleState.personId("Artist")

            run.handle.line.hold(read: "PeopleListCountSubscription")
            run.handle.fakePeople.publishPersonMembers(
                Self.members(2, named: "Member"),
                of: .members,
                personId: person
            )
            try await run.settled()
            let after = try run.window.elementFrame("Group 01")
            #expect(after.minY == before.minY - row)

            run.handle.line.release(call: "PeopleListCountSubscription")
            try await run.settled()
            #expect(try run.window.elementFrame("Group 01") == after)

            run.handle.fakePeople.publishSections(
                [
                    Self.section(.members, rows: 2),
                    Self.section(.memberOf, rows: 30),
                ],
                for: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame("Group 01") == after)
        }
    }

    @Test("The last member that leaves before the sections leaves no blank row")
    func theLastMemberThatLeavesBeforeTheSectionsLeavesNoBlankRow() async throws
    {
        let handle = Self.membersOverGroups(1)
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Members")
            try await run.settled()
            let before = try run.window.elementFrame("Group 01")
            let person = FakePeopleState.personId("Artist")

            run.handle.line.hold(read: "PeopleListCountSubscription")
            run.handle.fakePeople.publishPersonMembers(
                [],
                of: .members,
                personId: person
            )
            try await run.settled()
            let after = try run.window.elementFrame("Group 01")
            #expect(after.minY < before.minY)

            // The sections say the same, so no row was left to take out.
            run.handle.line.release(call: "PeopleListCountSubscription")
            run.handle.fakePeople.publishSections(
                [
                    Self.section(.members, rows: 0),
                    Self.section(.memberOf, rows: 30),
                ],
                for: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame("Group 01") == after)
        }
    }

    /// A page of `count` members over thirty groups they are in.
    private static func membersOverGroups(_ count: UInt32) -> FakeAppHandle {
        PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.members, rows: count),
                Self.section(.memberOf, rows: 30),
            ]
            people.persons[0].members = [
                .members: Self.members(Int(count), named: "Member"),
                .memberOf: Self.members(30, named: "Group"),
            ]
        }
    }

    @Test(
        "A row that arrives before its section counts it leaves the top row in place"
    )
    func aRowThatArrivesBeforeItsSectionCountsItLeavesTheTopRowInPlace()
        async throws
    {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.works, rows: 3),
                Self.section(.members, rows: 30),
            ]
            people.persons[0].members = [
                .members: Self.members(30, named: "Member")
            ]
            people.persons[0].works = Self.works(3)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Works")
            let scroll = try Self.pageScroll(in: run)
            try await Self.scrollToTop("Work 03", of: scroll, in: run)
            try await run.settled()
            let top = try run.window.elementFrame("Work 03")
            let offset = scroll.contentView.bounds.minY

            let person = FakePeopleState.personId("Artist")
            run.handle.fakePeople.publishPersonWorks(
                [Self.work(4, title: "Added Work")] + Self.works(3),
                shown: 4,
                personId: person
            )
            try await run.settled("the work to arrive") {
                scroll.contentView.bounds.minY > offset
            }
            #expect(try run.window.elementFrame("Work 03") == top)

            run.handle.fakePeople.publishSections(
                [
                    Self.section(.works, rows: 4),
                    Self.section(.members, rows: 30),
                ],
                for: person
            )
            try await run.settled()
            #expect(try run.window.elementFrame("Work 03") == top)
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
                + run.calls("people.subscribePersonListingView")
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
                shown: 9,
                personId: person
            )
            try await run.settled("the work to show under the heading") {
                try run.window.elementFrame("Added Work") == first
            }

            #expect(scroll.contentView.bounds.minY == 300)
        }
    }

    /// The Works heading is at the top of the page at the first offset, and a
    /// Works row at the second. Both are less far down than the section is
    /// tall.
    @Test(
        "A section that leaves with its heading or a row on top leaves the page there",
        arguments: [300, 430]
    )
    func aSectionThatLeavesFromTheTopLeavesThePageThere(offset: CGFloat)
        async throws
    {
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
            try await scroll.wheel(to: offset)
            try await run.settled()
            let page = try #require(scroll.documentView)
            let height = page.frame.height

            run.handle.fakePeople.publishSections(
                [
                    Self.section(.memberOf, rows: 2),
                    Self.section(.members, rows: 30),
                ],
                for: FakePeopleState.personId("Artist")
            )
            try await run.settled("the works to leave") {
                page.frame.height < height - 300
            }

            #expect(scroll.contentView.bounds.minY == offset)
            #expect(run.app.reportedBugs.operations.isEmpty)
        }
    }

    @Test("A row pushed past the ones its section shows leaves the page there")
    func aRowPushedPastItsSectionsEndLeavesThePageThere() async throws {
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [
                Self.section(.works, rows: 30, shown: 8),
                Self.section(.members, rows: 30),
            ]
            people.persons[0].members = [
                .members: Self.members(30, named: "Member")
            ]
            people.persons[0].works = Self.works(30)
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Works")
            let scroll = try Self.pageScroll(in: run)
            try await Self.scrollToTop("Work 08", of: scroll, in: run)
            try await run.settled()
            let last = try run.window.elementFrame("Work 08")
            let offset = scroll.contentView.bounds.minY

            run.handle.fakePeople.publishPersonWorks(
                [Self.work(31, title: "Added Work")] + Self.works(30),
                shown: 8,
                personId: FakePeopleState.personId("Artist")
            )
            try await run.settled("the row before it to take its place") {
                try run.window.elementFrame("Work 07") == last
            }

            #expect(scroll.contentView.bounds.minY == offset)
            #expect(run.app.reportedBugs.operations.isEmpty)
        }
    }

    /// Member of with `memberOf` rows, over eight works, over thirty members.
    private static func sections(memberOf: UInt32) -> [BridgeListedSection] {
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
    ) -> BridgeListedSection {
        BridgeListedSection.ofLibrary(
            kind: kind,
            count: UInt64(rows),
            shown: UInt64(shown ?? rows),
            most: UInt64(max(shown ?? rows, 5)),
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

    /// The rows of `count` works with two parts each, as core lists them: each
    /// work, then its parts.
    private static func worksWithParts(_ count: Int) -> [BridgePersonWork] {
        works(count)
            .flatMap { work in
                [work, part(1, of: work), part(2, of: work)]
            }
    }

    private static func part(_ number: Int, of work: BridgePersonWork)
        -> BridgePersonWork
    {
        BridgePersonWork(
            id: 1000 + work.id * 10 + Int64(number),
            work: BridgeWorkSummary(
                workId: "\(work.work.workId)-\(number)",
                title: "\(work.work.title) Part \(number)",
                composerNames: "Artist",
                representativeCover: nil
            ),
            part: true,
            pageWorkId: work.pageWorkId
        )
    }

    /// Scroll the page until the row `words` starts at the top of the view,
    /// which makes it the row that the page keeps there.
    private static func scrollToTop(
        _ words: String,
        of scroll: NSScrollView,
        in run: HarnessWindow
    ) async throws {
        let window = try #require(scroll.window)
        // An element's frame counts from the window's top, and a view's from
        // its bottom.
        let top =
            window.frame.height - scroll.convert(scroll.bounds, to: nil).maxY
            + scroll.contentInsets.top
        let below = try run.window.elementFrame(words).minY - top
        try await scroll.wheel(
            to: (scroll.contentView.bounds.minY + below).rounded(.down)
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
