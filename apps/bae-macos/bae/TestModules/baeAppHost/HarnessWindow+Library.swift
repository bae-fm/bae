import BaeKit
import Testing

@testable import MacServices

/// What a test reads of the library's lists, which list the screen reads and
/// the order of its rows, and the sorts it sets up.
extension HarnessWindow {
    /// Expects the screen to read `list`'s count and rows.
    func expectBrowse(_ list: BridgeAlbumsList) {
        #expect(calls("subscribeListCount").last == "\(list)")
        #expect(calls("subscribeListView").last?.hasPrefix("\(list), ") == true)
    }

    /// Whether the row of the button named `first` stands above the row of
    /// the button named `second`.
    func stands(_ first: String, above second: String) throws -> Bool {
        try middle(of: first).y < middle(of: second).y
    }

    /// Puts the sort of `slot` back once the window has closed.
    func restoreSort<
        List: WarmList,
        Criterion: SortCriterionRepresentable & Codable
    >(of slot: BrowseListSlot<List, Criterion>) {
        let criteria = slot.sortCriteria
        afterwards {
            do {
                try Self.setUpSort(criteria, of: slot)
            }
            catch {
                Issue.record("Could not restore the sort: \(error)")
            }
        }
    }

    /// Sets a fixture or restores the original sort through the slot's edits.
    static func setUpSort<
        List: WarmList,
        Criterion: SortCriterionRepresentable & Codable
    >(
        _ criteria: [Criterion],
        of slot: BrowseListSlot<List, Criterion>
    ) throws {
        let before = slot.sortCriteria
        guard before != criteria else { return }
        let first = try #require(before.first)
        let desired = try #require(criteria.first)
        let reporter = BugReports.recording()
        for criterion in before.dropFirst() {
            slot.removeSortCriterion(criterion.field)
        }
        if first.field != desired.field {
            try slot.replaceSortCriterion(
                first.field,
                with: desired.field,
                reportingTo: reporter
            )
        }
        for criterion in criteria.dropFirst() {
            slot.addSortCriterion(criterion.field)
        }
        for (current, desired) in zip(slot.sortCriteria, criteria)
        where current.direction != desired.direction {
            try slot.setSortDirection(
                desired.direction,
                for: desired.field,
                reportingTo: reporter
            )
        }
    }
}
