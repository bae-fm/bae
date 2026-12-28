import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The artist dropdown's found people (spec §9.2, *Long lists*): people who
/// arrive or leave above the rows in view leave those rows where they were.
@MainActor
@Suite("People picker")
struct MacPeoplePickerTests {
    @Test("a person who arrives above the picker's rows leaves them still")
    func aPersonWhoArrivesAboveLeavesThePickersRowsStill() async throws {
        let found = (0..<200).map(MacPeoplePickerFixture.person)
        var people = FakePeopleState()
        people.artistMatches = ["Person": found]
        people.catalogPeople = [
            "Person": .success(.searching(musicbrainzBusy: false))
        ]
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, people: people)
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            MacPeoplePickerFixture.peoplePicker(over: handle, clock: clock),
            size: MacPeoplePickerFixture.size,
            fake: line
        ) { window, host in
            // The search's pause and the catalogs', whose answer is the
            // loading row.
            try await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try MacPeoplePickerFixture.top(of: "Person 0", in: window)
                    != nil
            }
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            // The library's people arrived above the catalogs' loading row,
            // and the list still shows the first of them.
            #expect(scroll.contentView.bounds.origin.y == 0)
            #expect(
                try MacPeoplePickerFixture.top(of: "Person 199", in: window)
                    == nil
            )
            try await scroll.scroll(to: 300, settling: host)
            try await Wait.untilSettled(window: window, fake: line)
            let before = try #require(
                try MacPeoplePickerFixture.top(of: "Person 8", in: window)
            )
            let height = try #require(scroll.documentView).frame.height
            handle.fakePeople.publishArtistMatches(
                [MacPeoplePickerFixture.person(200)] + found,
                for: "Person",
                topRowMovedBy: 1
            )
            try await Wait.untilSettled(window: window, fake: line)
            #expect(try #require(scroll.documentView).frame.height > height)
            #expect(
                try MacPeoplePickerFixture.top(of: "Person 8", in: window)
                    == before
            )
        }
    }

    @Test("at the picker's end, rows that answer before their count stay")
    func peoplePickerRowsAheadOfTheirCountMoveNoRowAtTheEnd() async throws {
        let found = (0..<200).map(MacPeoplePickerFixture.person)
        var people = FakePeopleState()
        people.artistMatches = ["Person": found]
        people.catalogPeople = [
            "Person": .success(
                .answered(people: [], unreachable: nil, discogsPage: nil)
            )
        ]
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, people: people)
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            MacPeoplePickerFixture.peoplePicker(over: handle, clock: clock),
            size: MacPeoplePickerFixture.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try MacPeoplePickerFixture.top(of: "Person 0", in: window)
                    != nil
            }
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            let document = try #require(scroll.documentView)
            try await scroll.wheel(
                to: document.frame.height - scroll.contentView.bounds.height
            )
            try await Wait.untilSettled(window: window, fake: line)
            let before = try #require(
                try MacPeoplePickerFixture.top(of: "Person 199", in: window)
            )
            let height = document.frame.height
            // The rows' answer arrives, and the count's doesn't.
            line.hold(call: "PeopleListCountSubscription")
            handle.fakePeople.publishArtistMatches(
                [MacPeoplePickerFixture.person(200)] + found,
                for: "Person",
                topRowMovedBy: 1
            )
            try await Wait.untilSettled(window: window, fake: line)
            #expect(document.frame.height > height)
            #expect(
                try MacPeoplePickerFixture.top(of: "Person 199", in: window)
                    == before
            )
            line.release(call: "PeopleListCountSubscription")
            try await Wait.untilSettled(window: window, fake: line)
            #expect(
                try MacPeoplePickerFixture.top(of: "Person 199", in: window)
                    == before
            )
        }
    }

    @Test("a catalog's person who leaves above leaves the picker's rows still")
    func aCatalogsPersonWhoLeavesAboveLeavesThePickersRowsStill() async throws {
        var cataloged = (0..<200).map(MacPeoplePickerFixture.catalogPerson)
        var people = FakePeopleState()
        people.artistMatches = [
            "Person": (0..<2).map(MacPeoplePickerFixture.person)
        ]
        people.catalogPeople = [
            "Person": .success(
                .answered(people: cataloged, unreachable: nil, discogsPage: nil)
            )
        ]
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, people: people)
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            MacPeoplePickerFixture.peoplePicker(over: handle, clock: clock),
            size: MacPeoplePickerFixture.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try MacPeoplePickerFixture.top(of: "Catalog 0", in: window)
                    != nil
            }
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            // Past the library's two people, so a catalog's person is on top.
            try await scroll.scroll(to: 300, settling: host)
            try await Wait.untilSettled(window: window, fake: line)
            let before = try #require(
                try MacPeoplePickerFixture.top(of: "Catalog 8", in: window)
            )
            let height = try #require(scroll.documentView).frame.height
            cataloged.remove(at: 1)
            handle.fakePeople.publishCatalogPeople(
                .success(
                    .answered(
                        people: cataloged,
                        unreachable: nil,
                        discogsPage: nil
                    )
                ),
                for: "Person"
            )
            try await Wait.untilSettled(window: window, fake: line)
            #expect(try #require(scroll.documentView).frame.height < height)
            #expect(
                try MacPeoplePickerFixture.top(of: "Catalog 8", in: window)
                    == before
            )
        }
    }
}
