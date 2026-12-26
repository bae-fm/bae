import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import ScratchDefaults
import Testing
import baeTestSupport

@testable import MacServices

/// A browse slot saves its sort criteria in UserDefaults as the JSON of the
/// bridge's own sort types, and reads them back when the slot is made again.
/// A saved value it can't read whole is replaced by the default sort, never
/// by the part of it that decodes.
@MainActor
@Suite("Browse list slot sort persistence")
struct BrowseListSlotSortTests {
    private static let key = "sortCriteria"
    private static let defaultCriteria = [
        BridgeSortCriterion(field: .dateAdded, direction: .descending)
    ]

    private func makeSlot(
        _ defaults: UserDefaults
    ) -> BrowseListSlot<PaginatedList<BridgeAlbum>, BridgeSortCriterion> {
        BrowseListSlot(
            defaults: defaults,
            defaultsKey: Self.key,
            defaultCriterion: Self.defaultCriteria[0],
            makeList: { _ in
                PaginatedList(
                    queries: .fixed([], answers: UnansweredCount()),
                    onError: { _ in }
                )
            }
        )
    }

    @Test("nothing saved sorts by the default")
    func nothingSaved() throws {
        let defaults = ScratchDefaults()
        #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
    }

    @Test("chosen criteria survive making the slot again")
    func criteriaPersist() throws {
        let defaults = ScratchDefaults()
        let criteria = [
            BridgeSortCriterion(field: .artist, direction: .descending),
            BridgeSortCriterion(field: .year, direction: .ascending),
        ]
        let slot = makeSlot(defaults)
        try slot.replaceSortCriterion(
            .dateAdded,
            with: .artist,
            reportingTo: .recording()
        )
        slot.addSortCriterion(.year)

        #expect(makeSlot(defaults).sortCriteria == criteria)
    }

    @Test("an unknown field fails the whole saved list, not just its entry")
    func unknownFieldFailsWhole() throws {
        let defaults = ScratchDefaults()
        let saved = """
            [
              {"field": {"title": {}}, "direction": {"ascending": {}}},
              {"field": {"notARealField": {}}, "direction": {"ascending": {}}}
            ]
            """
        defaults.set(Data(saved.utf8), forKey: Self.key)

        #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
    }

    @Test("criteria saved as plain field and direction names sort by default")
    func plainNamesFail() throws {
        let defaults = ScratchDefaults()
        let saved = """
            [{"field": "title", "direction": "ascending"}]
            """
        defaults.set(Data(saved.utf8), forKey: Self.key)

        #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
    }

    @Test("a saved value that isn't data sorts by the default")
    func notData() throws {
        let defaults = ScratchDefaults()
        defaults.set("title", forKey: Self.key)

        #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
    }

    @Test("an empty saved list sorts by the default")
    func emptyList() throws {
        let defaults = ScratchDefaults()
        defaults.set(Data("[]".utf8), forKey: Self.key)

        let slot = makeSlot(defaults)
        #expect(slot.sortCriteria == Self.defaultCriteria)
    }

    @Test("saved criteria that repeat a field sort by the default")
    func repeatedSavedFieldSortsByDefault() throws {
        let defaults = ScratchDefaults()
        let criteria = [
            BridgeSortCriterion(field: .artist, direction: .ascending),
            BridgeSortCriterion(field: .artist, direction: .descending),
        ]
        defaults.set(try JSONEncoder().encode(criteria), forKey: Self.key)

        let slot = makeSlot(defaults)
        #expect(slot.sortCriteria == Self.defaultCriteria)
    }

    @Test("sort edits keep at least one criterion and each field appears once")
    func editsKeepCriteriaValid() throws {
        let defaults = ScratchDefaults()
        let slot = makeSlot(defaults)
        #expect(!slot.sortChoices.canRemove)
        slot.removeSortCriterion(.dateAdded)
        #expect(slot.sortCriteria == Self.defaultCriteria)

        slot.addSortCriterion(.artist)
        slot.addSortCriterion(.artist)
        #expect(slot.sortChoices.canRemove)
        #expect(slot.sortCriteria.map(\.field) == [.dateAdded, .artist])
        let reporter = RecordingBugReporter()
        try slot.replaceSortCriterion(
            .dateAdded,
            with: .artist,
            reportingTo: BugReports(reporter)
        )
        try slot.replaceSortCriterion(
            .dateAdded,
            with: .dateAdded,
            reportingTo: BugReports(reporter)
        )
        #expect(slot.sortCriteria.map(\.field) == [.dateAdded, .artist])
        #expect(throws: BridgeError.self) {
            try slot.replaceSortCriterion(
                .title,
                with: .year,
                reportingTo: BugReports(reporter)
            )
        }
        try slot.replaceSortCriterion(
            .artist,
            with: .year,
            reportingTo: BugReports(reporter)
        )
        #expect(slot.sortCriteria.map(\.field) == [.dateAdded, .year])
        #expect(slot.sortCriteria.last?.direction == .ascending)
        #expect(
            slot.sortChoices.availableFields
                == BridgeSortField.allCases.filter {
                    $0 != .dateAdded && $0 != .year
                }
        )
        slot.removeSortCriterion(.dateAdded)
        #expect(slot.sortCriteria.map(\.field) == [.year])
        #expect(!slot.sortChoices.canRemove)
    }
}
