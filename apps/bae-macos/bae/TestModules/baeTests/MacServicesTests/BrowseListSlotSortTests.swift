import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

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
        _ defaults: UserDefaults,
        onInvalidSavedSort: () -> Void = {
            Issue.record("Unexpected invalid sort")
        }
    ) -> BrowseListSlot<PaginatedList<BridgeAlbum>, BridgeSortCriterion> {
        BrowseListSlot(
            defaults: defaults,
            defaultsKey: Self.key,
            defaultCriterion: Self.defaultCriteria[0],
            onInvalidSavedSort: onInvalidSavedSort,
            makeList: { _ in
                PaginatedList(
                    queries: .fixed([], answers: UnansweredCount()),
                    onError: { _ in }
                )
            }
        )
    }

    private func withDefaults(
        _ body: (UserDefaults) throws -> Void
    ) throws {
        let suite = "BrowseListSlotSortTests.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        try body(defaults)
    }

    @Test("nothing saved sorts by the default")
    func nothingSaved() throws {
        try withDefaults { defaults in
            #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
        }
    }

    @Test("chosen criteria survive making the slot again")
    func criteriaPersist() throws {
        try withDefaults { defaults in
            let criteria = [
                BridgeSortCriterion(field: .artist, direction: .descending),
                BridgeSortCriterion(field: .year, direction: .ascending),
            ]
            let slot = makeSlot(defaults)
            try slot.replaceSortCriterion(
                .dateAdded,
                with: .artist,
                reportingTo: RecordingBugReporter()
            )
            slot.addSortCriterion(.year)

            #expect(makeSlot(defaults).sortCriteria == criteria)
        }
    }

    @Test("an unknown field fails the whole saved list, not just its entry")
    func unknownFieldFailsWhole() throws {
        try withDefaults { defaults in
            let saved = """
                [
                  {"field": {"title": {}}, "direction": {"ascending": {}}},
                  {"field": {"notARealField": {}}, "direction": {"ascending": {}}}
                ]
                """
            defaults.set(Data(saved.utf8), forKey: Self.key)

            #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
        }
    }

    @Test("criteria saved as plain field and direction names sort by default")
    func plainNamesFail() throws {
        try withDefaults { defaults in
            let saved = """
                [{"field": "title", "direction": "ascending"}]
                """
            defaults.set(Data(saved.utf8), forKey: Self.key)

            #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
        }
    }

    @Test("a saved value that isn't data sorts by the default")
    func notData() throws {
        try withDefaults { defaults in
            defaults.set("title", forKey: Self.key)

            #expect(makeSlot(defaults).sortCriteria == Self.defaultCriteria)
        }
    }

    @Test("an empty saved list sorts by the default")
    func emptyList() throws {
        try withDefaults { defaults in
            defaults.set(Data("[]".utf8), forKey: Self.key)

            var notices = 0
            let slot = makeSlot(defaults) { notices += 1 }
            #expect(slot.sortCriteria == Self.defaultCriteria)
            #expect(notices == 1)
        }
    }

    @Test("saved criteria that repeat a field sort by the default")
    func repeatedSavedFieldSortsByDefault() throws {
        try withDefaults { defaults in
            let criteria = [
                BridgeSortCriterion(field: .artist, direction: .ascending),
                BridgeSortCriterion(field: .artist, direction: .descending),
            ]
            defaults.set(try JSONEncoder().encode(criteria), forKey: Self.key)

            var notices = 0
            let slot = makeSlot(defaults) { notices += 1 }
            #expect(slot.sortCriteria == Self.defaultCriteria)
            #expect(notices == 1)
        }
    }

    @Test("sort edits keep at least one criterion and each field appears once")
    func editsKeepCriteriaValid() throws {
        try withDefaults { defaults in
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
                reportingTo: reporter
            )
            try slot.replaceSortCriterion(
                .dateAdded,
                with: .dateAdded,
                reportingTo: reporter
            )
            #expect(slot.sortCriteria.map(\.field) == [.dateAdded, .artist])
            #expect(throws: BridgeError.self) {
                try slot.replaceSortCriterion(
                    .title,
                    with: .year,
                    reportingTo: reporter
                )
            }
            try slot.replaceSortCriterion(
                .artist,
                with: .year,
                reportingTo: reporter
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
}
