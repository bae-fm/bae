import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import IosStorage
import SwiftUI
import XCTest

@testable import IosLibrary
@testable import ShotsHarness
@testable import baeAppTestSupport

/// Each long list keeps the row at its top on screen where it was as rows come
/// above the rows on screen.
///
/// Spec, §9.2, *Long lists*.
final class ListTopRowTests: HostedTestCase {
    @MainActor
    func testASyncThatAddsFiveScreensAboveLeavesTheTopRowInPlace() async throws {
        let names = Recorded(Self.numbered("Artist", 200))
        let (library, screen) = try await peopleList(.artists, names: names, showing: "Artist 000")
        try await screen.scroll(1000)
        try await screen.untilSettled("the list to scroll")
        let before = try library.lastRowsOnScreen("listView.setVisible")
        let added = 5 * (before.last - before.first + 1)

        try await assertStays("Artist 018", on: screen) {
            names.change { $0 = Self.numbered("Added", Int(added)) + $0 }
            try rerunListReads(of: library)
        }

        XCTAssertEqual(
            try library.lastRowsOnScreen("listView.setVisible"),
            BridgeRowsOnScreen(
                first: before.first + added,
                last: before.last + added,
                keepsTopRow: true
            )
        )
    }

    @MainActor
    func testAComposerThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        let names = Recorded(Self.numbered("Composer", 100))
        let (library, screen) = try await peopleList(
            .composers,
            names: names,
            showing: "Composer 000"
        )
        try await screen.scroll(1000)

        try await assertStays("Composer 018", on: screen) {
            names.change { $0 = ["Added"] + $0 }
            try rerunListReads(of: library)
        }
    }

    /// The row on top is then too far up for the list to build it at the offset
    /// it had.
    @MainActor
    func testComposersThatLeaveWithTheCutOneLeaveTheTopRowInPlace() async throws {
        let all = Self.numbered("Composer", 200)
        let names = Recorded(all)
        let (library, screen) = try await peopleList(
            .composers,
            names: names,
            showing: "Composer 000"
        )
        try await screen.scroll(3000)
        try await screen.untilSettled("the list to scroll")
        let top = try topRow("Composer ", on: screen)
        let index = try XCTUnwrap(all.firstIndex { top.contains($0) })

        try await assertStays(all[index], on: screen) {
            names.change { $0 = Array(all[..<5] + all[index...]) }
            try rerunListReads(of: library)
        }
    }

    @MainActor
    func testAPersonTheMergeFinderFindsAboveLeavesTheTopRowInPlace() async throws {
        let candidates = Self.numbered("Person", 60).map(BridgeMergeCandidate.named)
        let (library, screen) = try await mergeFinder(over: candidates)
        try await screen.scroll(600)

        try await assertStays("Person 012", on: screen) {
            library.handle.fakePeople.publishMergeCandidates(
                [BridgeMergeCandidate.named("Added")] + candidates,
                personId: "kept",
                for: "",
                topRowMovedBy: 1
            )
        }
    }

    @MainActor
    func testAnAlbumThatArrivesAboveOnAPersonsPageLeavesTheTopRowInPlace() async throws {
        let albums = Self.numbered("Album", 60).map(Self.appearance)
        let library = Self.libraryWithPerson(albums: albums)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: "kept"),
            showing: .button(containing: "Album 000"),
            for: self
        )

        try await assertStays("Album 000", on: screen) {
            library.handle.fakePeople.publishPersonSection(
                [Self.appearance("Added")] + albums,
                of: .albums,
                personId: "kept"
            )
        }

        // The section draws its first rows alone, so it asks core to follow
        // none of them, and draws the one that arrived.
        XCTAssertNotNil(screen.find(.any(containing: "Added")))
        XCTAssertEqual(
            library.line.calls.all.filter {
                $0.name == "peopleList.setVisible" && $0.arguments.hasSuffix("keeps")
            },
            []
        )
    }

    @MainActor
    func testAnAlbumThatArrivesAboveInAWholeSectionLeavesTheTopRowInPlace() async throws {
        let albums = Self.numbered("Album", 60).map(Self.appearance)
        let library = Self.libraryWithPerson(albums: albums)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .personSection(personId: "kept", kind: .albums),
            showing: .button(containing: "Album 000"),
            for: self
        )
        try await screen.scroll(1000)

        try await assertStays("Album 018", on: screen) {
            library.handle.fakePeople.publishPersonSection(
                [Self.appearance("Added")] + albums,
                of: .albums,
                personId: "kept"
            )
        }
    }

    @MainActor
    func testAReleaseThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        let releases = Self.numbered("Release", 100).map(Self.release)
        let library = FakeLibrary(transfers: .init(releases: [.all: releases]))
        let screen = try await HostedScreen.fakeView(
            IosStorageReleases(back: Text("Storage")),
            in: library,
            for: self
        )
        try await screen.untilSettled("Releases to list its releases") {
            screen.find(.any(containing: "Release 000")) != nil
        }
        try await screen.scroll(1000)

        try await assertStays("Release 018", on: screen) {
            library.handle.fakeTransfers.owePhoneReleaseRows(
                [Self.release("Added")] + releases,
                filter: .all
            )
        }
    }

    @MainActor
    func testAPinThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        let pins = Self.numbered("Pin", 100).map(Self.pin)
        let library = FakeLibrary(
            transfers: .init(
                downloads: pins,
                downloadCounts: BridgeDownloadCounts(
                    total: BridgeDownloadProgress(queued: 100, active: 0, waiting: 0, failed: 0),
                    hasEntries: true,
                    hasFailures: false,
                    wait: nil,
                    paused: false
                )
            )
        )
        let screen = try await HostedScreen.fakeView(
            IosStoragePinning(back: Text("Albums")),
            in: library,
            for: self
        )
        try await screen.untilSettled("Pinning to list its queue") {
            screen.find(.any(containing: "Pin 000")) != nil
        }
        try await screen.scroll(1000)

        try await assertStays("Pin 018", on: screen) {
            library.handle.fakeTransfers.oweDownloadRows([Self.pin("Added")] + pins)
        }
    }

    /// The library's `view` over the people `names` names, which a change of
    /// them and `rerunListReads` publishes, once it shows `first`.
    @MainActor
    private func peopleList(
        _ view: LibraryView,
        names: Recorded<[String]>,
        showing first: String
    ) async throws -> (FakeLibrary, HostedScreen) {
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                browseRows: { list in
                    switch list {
                    case .albumGrid: .albums(rows: [])
                    case .artists: .artists(rows: names.value.map(Self.artist))
                    case .composers: .composers(rows: names.value.map(Self.composer))
                    }
                },
                albumChange: .list
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            on: view,
            showing: .button(containing: first),
            for: self
        )
        return (library, screen)
    }

    /// Publishes the artists and composers lists' rows as they are now.
    @MainActor
    private func rerunListReads(of library: FakeLibrary) throws {
        try XCTUnwrap(library.handle.albums() as? FakeAlbums).rerunListReads()
    }
}

/// A row that arrives above the top row of a section of a person's page moves
/// where the page ends that section.
extension ListTopRowTests {
    /// The list's answer says where the page ends a Works section, and a part
    /// under one of the first five works moves that end.
    @MainActor
    func testAPartAboveTheLastShownRowLeavesTheTopRowInPlace() async throws {
        var works = Self.worksWithParts(Self.numbered("Work", 7))
        // The last row that the page shows of the section.
        let row = works[14].work.title
        let library = Self.libraryWithPerson(
            sections: [
                Self.section(.works, rows: 7, shown: 15),
                Self.section(.members, rows: 20),
            ],
            members: [.members: Self.members(Self.numbered("Member", 20))],
            works: works
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: "kept"),
            showing: .button(containing: "Work 000"),
            for: self
        )
        try await screen.scroll(untilAtTop: .button(containing: row))

        works.insert(Self.part(3, of: works[0]), at: 3)
        try await assertStays(row, on: screen) {
            library.handle.fakePeople.publishPersonWorks(works, shown: 16, personId: "kept")
        }
        try await assertStays(row, on: screen) {
            library.handle.fakePeople.publishSections(
                [
                    Self.section(.works, rows: 7, shown: 16),
                    Self.section(.members, rows: 20),
                ],
                for: "kept"
            )
        }
    }

    /// The sections answer apart from a section's list, which can hear of a
    /// new row first.
    @MainActor
    func testAMemberThatArrivesBeforeItsSectionCountsItLeavesTheTopRowInPlace() async throws {
        let members = Self.numbered("Member", 3)
        let groups = Self.numbered("Group", 20)
        let library = Self.libraryWithPerson(
            sections: [
                Self.section(.members, rows: 3),
                Self.section(.memberOf, rows: 20),
            ],
            members: [.members: Self.members(members), .memberOf: Self.members(groups)]
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: "kept"),
            showing: .button(containing: "Member 000"),
            for: self
        )
        try await screen.scroll(untilAtTop: .button(containing: "Member 002"))

        try await assertStays("Member 002", on: screen) {
            library.handle.fakePeople.publishPersonMembers(
                Self.members(["Added"] + members),
                of: .members,
                personId: "kept"
            )
        }
        try await assertStays("Member 002", on: screen) {
            library.handle.fakePeople.publishSections(
                [
                    Self.section(.members, rows: 4),
                    Self.section(.memberOf, rows: 20),
                ],
                for: "kept"
            )
        }
    }

    /// A list's first window can have fewer rows than the page shows of the
    /// section, as the three of a screen that holds no row yet.
    @MainActor
    func testAFirstWindowShorterThanItsSectionLeavesTheSectionItsPlaces()
        async throws
    {
        let members = Self.numbered("Member", 5)
        let library = Self.libraryWithPerson(
            sections: [
                Self.section(.members, rows: 5),
                Self.section(.memberOf, rows: 20),
            ],
            members: [.memberOf: Self.members(Self.numbered("Group", 20))]
        )
        library.handle.fakePeople.publishPersonMembers(
            Self.members(Array(members.prefix(3))),
            of: .members,
            personId: "kept",
            count: 5
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: "kept"),
            showing: .button(containing: "Member 000"),
            for: self
        )

        try await assertStays("Group 000", on: screen) {
            library.handle.fakePeople.publishPersonMembers(
                Self.members(members),
                of: .members,
                personId: "kept"
            )
        }
    }

    @MainActor
    func testAMemberThatLeavesBeforeTheCountLeavesNoBlankRow() async throws {
        let members = Self.numbered("Member", 3)
        let library = Self.libraryWithMembersOverGroups(members)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: "kept"),
            showing: .button(containing: "Member 000"),
            for: self
        )
        let group = HostedQuery.button(containing: "Group 000")
        let before = try await screen.element(group).frame
        let first = try await screen.element(.button(containing: "Member 000")).frame
        let second = try await screen.element(.button(containing: "Member 001")).frame

        library.handle.line.hold(read: "PeopleListCountSubscription")
        library.handle.fakePeople.publishPersonMembers(
            Self.members(Array(members.prefix(2))),
            of: .members,
            personId: "kept"
        )
        try await screen.untilSettled("the member to leave")
        let after = try await screen.element(group).frame
        XCTAssertEqual(after.minY, before.minY - (second.minY - first.minY), accuracy: 0.5)

        try await assertStays("Group 000", on: screen) {
            library.handle.line.release(call: "PeopleListCountSubscription")
            library.handle.fakePeople.publishSections(
                [
                    Self.section(.members, rows: 2),
                    Self.section(.memberOf, rows: 20),
                ],
                for: "kept"
            )
        }
    }

    @MainActor
    func testTheLastMemberThatLeavesBeforeTheSectionsLeavesNoBlankRow()
        async throws
    {
        let library = Self.libraryWithMembersOverGroups(["Member 000"])
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: "kept"),
            showing: .button(containing: "Member 000"),
            for: self
        )
        let group = HostedQuery.button(containing: "Group 000")
        let before = try await screen.element(group).frame

        library.handle.line.hold(read: "PeopleListCountSubscription")
        library.handle.fakePeople.publishPersonMembers(
            [],
            of: .members,
            personId: "kept"
        )
        try await screen.untilSettled("the member to leave")
        let after = try await screen.element(group).frame
        XCTAssertLessThan(after.minY, before.minY)

        // The sections say the same, so no row was left to take out.
        try await assertStays("Group 000", on: screen) {
            library.handle.line.release(call: "PeopleListCountSubscription")
            library.handle.fakePeople.publishSections(
                [
                    Self.section(.members, rows: 0),
                    Self.section(.memberOf, rows: 20),
                ],
                for: "kept"
            )
        }
    }
}

/// Rows that arrive above the top row while the person scrolls leave the scroll
/// going.
extension ListTopRowTests {
    /// How far a row's move can be from the scroll's: a row's place on screen is
    /// a sum of its place in the content and the scroll's offset, and on a
    /// screen of three pixels a point neither is a whole number.
    private static let rounding: CGFloat = 0.001

    @MainActor
    func testAComposerThatArrivesDuringADragLeavesTheRowsUnderTheFinger() async throws {
        try await assertDragGoesOn(asArrive: 1)
    }

    @MainActor
    func testScreensOfComposersThatArriveDuringADragLeaveTheRowsUnderTheFinger() async throws {
        try await assertDragGoesOn(asArrive: 60)
    }

    @MainActor
    func testAComposerThatArrivesDuringACoastLeavesItGoing() async throws {
        try await assertCoastGoesOn(asArrive: 1)
    }

    @MainActor
    func testScreensOfComposersThatArriveDuringACoastLeaveItGoing() async throws {
        try await assertCoastGoesOn(asArrive: 60)
    }

    /// Drags the composers while `count` more arrive above, and checks that
    /// each frame moves the rows as far as the finger, or not at all.
    @MainActor
    private func assertDragGoesOn(asArrive count: Int) async throws {
        let step: CGFloat = 7
        let names = Recorded(Self.numbered("Composer", 200))
        let (library, screen) = try await peopleList(
            .composers,
            names: names,
            showing: "Composer 000"
        )
        try await screen.scroll(1000)
        let finger = try fingerDown(on: screen)
        // The first steps go to the drag's start, before the rows follow.
        for _ in 0..<4 { try await finger.moveUp(step) }

        var rows = rowTops("Composer ", on: screen)
        let drag = { @MainActor in
            try await finger.moveUp(step)
            rows = try self.assertMoved("Composer ", on: screen, from: rows) {
                abs($0 + step) < Self.rounding
            }
        }
        names.change { $0 = Self.numbered("Added", count) + $0 }
        try rerunListReads(of: library)
        try await whileAnswersArrive(on: library.line, drag)
        for _ in 0..<8 { try await drag() }
        try await finger.lift()
    }

    /// Lets go of a drag of the composers and has `count` more arrive above
    /// while they coast, and checks that they coast on.
    @MainActor
    private func assertCoastGoesOn(asArrive count: Int) async throws {
        let names = Recorded(Self.numbered("Composer", 200))
        let (library, screen) = try await peopleList(
            .composers,
            names: names,
            showing: "Composer 000"
        )
        try await screen.scroll(1000)
        let finger = try fingerDown(on: screen)
        for _ in 0..<12 { try await finger.moveUp(21) }
        try await finger.lift()
        let scroll = try screen.scrollViewUnderMiddle()
        XCTAssertTrue(scroll.isDecelerating)

        // The coast moves the rows up by a step that shrinks. Rows that lost
        // their place would go down.
        var rows = rowTops("Composer ", on: screen)
        let coast = { @MainActor in
            await DisplayFrames.wait()
            rows = try self.assertMoved("Composer ", on: screen, from: rows) {
                $0 < Self.rounding
            }
        }
        names.change { $0 = Self.numbered("Added", count) + $0 }
        try rerunListReads(of: library)
        try await whileAnswersArrive(on: library.line, coast)

        // The coast runs on real time, so it has to last the few frames until
        // the answers are in.
        XCTAssertTrue(scroll.isDecelerating)
        let before = scroll.contentOffset.y
        await DisplayFrames.wait()
        XCTAssertGreaterThan(scroll.contentOffset.y, before)
    }
}

/// A scroll asks for a layout, and that layout can be what has SwiftUI take the
/// rows that arrived. The scroll view then hears of them before the layout has
/// moved their views.
extension ListTopRowTests {
    @MainActor
    func testRowsThatArriveAsAScrollLaysOutLeaveTheTopRowInPlace() async throws {
        let step: CGFloat = 7
        let names = ShownNames(Self.numbered("Composer", 200))
        let screen = try await HostedScreen.viewOnFakeHost(NamedRows(names: names), for: self)
        try await screen.scroll(1000)
        try await screen.untilSettled("the list to scroll")
        let scroll = try screen.scrollViewUnderMiddle()
        // The list builds rows off screen too, and places none of those yet.
        let rows = rowTops("Composer ", on: screen)
            .filter { screen.window.bounds.minY..<screen.window.bounds.maxY ~= $0.value }

        names.shown = Self.numbered("Added", 60) + names.shown
        scroll.contentOffset.y += step
        screen.window.layoutIfNeeded()

        _ = try assertMoved("Composer ", on: screen, from: rows) { abs($0 + step) < Self.rounding }
    }
}

/// Another view can ask for a layout before SwiftUI's update has ended. The
/// scroll view then looks for the top row while SwiftUI still hides its view
/// at its new place.
extension ListTopRowTests {
    @MainActor
    func testRowsThatLeaveBeforeTheTopRowIsBuiltLeaveItInPlace() async throws {
        let all = Self.numbered("Composer", 200)
        let names = PlacedNames(all)
        let screen = try await HostedScreen.viewOnFakeHost(PlacedRows(names: names), for: self)
        try await screen.scroll(3000)
        try await screen.untilSettled("the list to scroll")
        let top = try topRow("Composer ", on: screen)
        let index = try XCTUnwrap(all.firstIndex { top.contains($0) })
        names.duringUpdate = { screen.window.layoutIfNeeded() }

        try await assertStays(all[index], on: screen) {
            names.keep(all[..<5], and: all[index...])
        }
    }
}

/// The names of a list that core reads, and how far core moved its top row.
@MainActor
@Observable
private final class PlacedNames: TopRowKeeping {
    private(set) var shown: [String]
    private(set) var topRowMovedBy = 0
    @ObservationIgnored
    var duringUpdate: () -> Void = {}

    init(_ shown: [String]) {
        self.shown = shown
    }

    func showTop(_: RowLoadID?, kept _: Bool) {}

    /// Leaves `first`, and `rest` from the top row on.
    func keep(_ first: ArraySlice<String>, and rest: ArraySlice<String>) {
        shown = Array(first + rest)
        topRowMovedBy = first.endIndex - rest.startIndex
    }
}

/// Rows at the places of a list. The first is taller than the others, as the
/// first play of a day is, which has the day's heading over it.
private struct PlacedRows: View {
    let names: PlacedNames

    var body: some View {
        let shown = names.shown
        let moved = names.topRowMovedBy
        let places = ListPlace.places(
            in: LoadEpoch(instance: ObjectIdentifier(names)),
            positions: shown.indices
        ) { shown[$0] }
        ScrollView {
            LazyVStack(spacing: 0) {
                ForEach(places) { place in
                    Text(verbatim: shown[place.load.index])
                        .frame(height: place.load.index == 0 ? 108 : 56)
                        .keptRow(place, movedSince: moved, of: names) { names.shown.count }
                }
            }
        }
        .keepsTopRow(reading: { nil }, revision: { names.shown })
        .onChange(of: shown) { names.duringUpdate() }
    }
}

private struct NamedRows: View {
    let names: ShownNames

    var body: some View {
        ScrollView {
            LazyVStack(spacing: 0) {
                ForEach(names.shown, id: \.self) { name in
                    Text(verbatim: name)
                        .frame(height: 56)
                        .keptRow(id: name)
                }
            }
        }
        .keepsTopRow(reading: { nil }, revision: { names.shown })
    }
}

/// The rows the tests give their lists.
extension ListTopRowTests {
    nonisolated private static func artist(_ name: String) -> BridgeArtistSummary {
        BridgeArtistSummary(
            personId: name,
            name: name,
            countLine: BridgeCountLabel(key: "core.library.album_count", count: 2),
            image: nil
        )
    }

    nonisolated private static func composer(_ name: String) -> BridgeComposerSummary {
        BridgeComposerSummary(
            personId: name,
            name: name,
            countLine: BridgeCountLabel(key: "core.library.work_count", count: 2),
            image: nil
        )
    }

    /// A library with one person, whose page a phone cuts to five of `albums`
    /// over five of its members, so the page is taller than the screen.
    @MainActor
    private static func libraryWithPerson(albums: [BridgeAlbumAppearance]) -> FakeLibrary {
        let members = members(numbered("Member", 5))
        return libraryWithPerson(
            sections: [
                BridgeListedSection.ofLibrary(
                    kind: .albums,
                    count: UInt64(albums.count),
                    shown: 5,
                    most: 5,
                    showsSeeAll: true
                ),
                section(.members, rows: 5),
                section(.memberOf, rows: 5),
            ],
            albums: [.albums: albums],
            members: [.members: members, .memberOf: members]
        )
    }

    /// A library with one person, whose page has the members `names` over
    /// twenty groups they are in.
    @MainActor
    private static func libraryWithMembersOverGroups(_ names: [String]) -> FakeLibrary {
        libraryWithPerson(
            sections: [
                section(.members, rows: names.count),
                section(.memberOf, rows: 20),
            ],
            members: [
                .members: members(names),
                .memberOf: members(numbered("Group", 20)),
            ]
        )
    }

    /// A library with one person, whose page has `sections` of those rows.
    @MainActor
    private static func libraryWithPerson(
        sections: [BridgeListedSection],
        albums: [BridgePersonSectionKind: [BridgeAlbumAppearance]] = [:],
        members: [BridgeMembershipSection: [BridgePersonMember]] = [:],
        works: [BridgePersonWork] = []
    ) -> FakeLibrary {
        let person = FakePerson(
            head: BridgePersonHead(
                personId: "kept",
                name: "Kept",
                picture: nil,
                alsoKnownAs: [],
                linked: [],
                unlinked: []
            ),
            sections: sections,
            albums: albums,
            members: members,
            works: works
        )
        return FakeLibrary(
            handle: FakeAppHandle(albumRows: [], people: FakePeopleState(persons: [person]))
        )
    }

    /// A section of `rows`, all of which the page shows, or the first `shown`.
    private static func section(
        _ kind: BridgePersonSectionKind,
        rows: Int,
        shown: Int? = nil
    ) -> BridgeListedSection {
        BridgeListedSection.ofLibrary(
            kind: kind,
            count: UInt64(rows),
            shown: UInt64(shown ?? rows),
            most: UInt64(max(shown ?? rows, 5)),
            showsSeeAll: shown != nil
        )
    }

    private static func members(_ names: [String]) -> [BridgePersonMember] {
        names.map {
            BridgePersonMember(personId: $0, name: $0, picture: nil, instruments: [])
        }
    }

    /// The rows of the works `names` with two parts each, as core lists them:
    /// each work, then its parts.
    private static func worksWithParts(_ names: [String]) -> [BridgePersonWork] {
        names.enumerated()
            .flatMap { index, name in
                let work = BridgePersonWork(
                    id: Int64(index),
                    work: workSummary(name),
                    part: false,
                    pageWorkId: name
                )
                return [work, part(1, of: work), part(2, of: work)]
            }
    }

    private static func part(_ number: Int, of work: BridgePersonWork) -> BridgePersonWork {
        BridgePersonWork(
            id: 1000 + work.id * 10 + Int64(number),
            work: workSummary("\(work.work.title) Part \(number)"),
            part: true,
            pageWorkId: work.pageWorkId
        )
    }

    private static func workSummary(_ name: String) -> BridgeWorkSummary {
        BridgeWorkSummary(
            workId: name,
            title: name,
            composerNames: "Kept",
            representativeCover: nil
        )
    }

    private static func appearance(_ name: String) -> BridgeAlbumAppearance {
        var appearance = FakeAlbumPage.twelveDiscs.appearance
        appearance.album.id = name
        appearance.album.title = name
        return appearance
    }

    private static func release(_ name: String) -> BridgePhoneReleaseRow {
        BridgePhoneReleaseRow(
            releaseId: name,
            title: name,
            artistLine: .named("Orna Fellwick"),
            totalSize: 50_000_000,
            place: .inCloud,
            cover: nil
        )
    }

    private static func pin(_ name: String) -> BridgeDownloadOp {
        BridgeDownloadOp(
            releaseId: name,
            kind: .pin,
            fileCount: 4,
            totalSize: 120_000_000,
            release: BridgeQueuedRelease(title: name),
            createdAt: 1,
            state: .queued
        )
    }
}
