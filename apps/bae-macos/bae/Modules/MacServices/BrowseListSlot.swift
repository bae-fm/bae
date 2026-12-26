import BaeKit
import BaeKitConcurrency
import BaeKitServices
import Foundation
import OSLog
import Observation

private let logger = Logger.bae("BrowseListSlot")

/// A list a slot keeps open between mode switches: it reads its first rows
/// when asked, and stops reading when the slot replaces it.
@MainActor
public protocol WarmList: AnyObject {
    func load(replacing old: Self?) async
    func cancel()
}

extension PaginatedList: WarmList {}

/// What one library-browse mode keeps: its open list, its
/// live subscriptions, the persisted sort criteria, and the
/// reload task that rebuilds the list when the criteria change. The album,
/// composer, and artist modes are three instances of this shape; whether a
/// slot loads eagerly (albums, at session construction) or on first mode
/// switch (composers, artists) is the call site's choice via `startLoad()`
/// vs `ensureLoaded()`.
@MainActor
@Observable
public final class BrowseListSlot<
    List: WarmList,
    Criterion: SortCriterionRepresentable & Codable
> {
    /// A list the slot shows, with the sort criteria it reads.
    public struct Shown {
        public let list: List
        public let sortCriteria: [Criterion]
    }

    /// The list the slot shows. The first list shows once its first rows have
    /// arrived or its first read has failed, and so does a list that follows
    /// one whose first read failed. A list that replaces one with no such
    /// failure shows once its rows, count and headings have answered with no
    /// read failed. Its criteria differ from `sortCriteria` until the list the
    /// new criteria make replaces it.
    public private(set) var shown: Shown?
    /// The sort criteria the person chose, which the next list reads.
    public private(set) var sortCriteria: [Criterion]

    public var sortChoices: SortCriterionChoices<Criterion> {
        SortCriterionChoices(criteria: sortCriteria)
    }

    public var list: List? { shown?.list }

    private let reloadTask = CancellableTaskSlot()

    private let persist: ([Criterion]) -> Void
    private let makeList: ([Criterion]) -> List

    public init(
        defaults: UserDefaults,
        defaultsKey: String,
        defaultCriterion: Criterion,
        makeList: @escaping ([Criterion]) -> List
    ) {
        persist = { defaults.setEncoded($0, forKey: defaultsKey) }
        self.makeList = makeList
        sortCriteria = Self.loadCriteria(
            defaults: defaults,
            key: defaultsKey,
            defaultCriterion: defaultCriterion
        )
    }

    #if DEBUG
        /// A slot that shows `shown` from the start, for a preview or a test.
        /// It saves no sort to any preferences.
        public init(showing shown: Shown) {
            self.shown = shown
            sortCriteria = shown.sortCriteria
            persist = { _ in }
            makeList = { _ in shown.list }
        }
    #endif

    /// Replace the sort criteria, persist them, and rebuild the list.
    private func setSortCriteria(_ criteria: [Criterion]) {
        sortCriteria = criteria
        persist(criteria)
        startLoad()
    }

    public func addSortCriterion(_ field: Criterion.Field) {
        guard !sortCriteria.contains(where: { $0.field == field }) else {
            logger.info(
                "The sort already includes \(String(reflecting: field)). Skipping the add."
            )
            return
        }
        setSortCriteria(
            sortCriteria + [Criterion(field: field, direction: .ascending)]
        )
    }

    public func replaceSortCriterion(
        _ field: Criterion.Field,
        with replacement: Criterion.Field,
        reportingTo reporter: BugReports
    ) throws {
        guard let index = sortCriteria.firstIndex(where: { $0.field == field })
        else {
            throw logger.reportBug(
                operation: "Replace sort field",
                detail: AppBug(
                    "The current sort has no such field.",
                    localDetail: String(reflecting: field)
                ),
                to: reporter
            )
        }
        guard !sortCriteria.contains(where: { $0.field == replacement }) else {
            logger.info(
                "The sort already includes \(String(reflecting: replacement)). Skipping the replacement."
            )
            return
        }
        var criteria = sortCriteria
        criteria[index] = Criterion(
            field: replacement,
            direction: criteria[index].direction
        )
        setSortCriteria(criteria)
    }

    public func setSortDirection(
        _ direction: BridgeSortDirection,
        for field: Criterion.Field,
        reportingTo reporter: BugReports
    ) throws {
        guard let index = sortCriteria.firstIndex(where: { $0.field == field })
        else {
            throw logger.reportBug(
                operation: "Change sort direction",
                detail: AppBug(
                    "The current sort has no such field.",
                    localDetail: String(reflecting: field)
                ),
                to: reporter
            )
        }
        guard sortCriteria[index].direction != direction else {
            logger.info(
                "The sort already uses \(String(reflecting: direction)) for \(String(reflecting: field)). Skipping the direction change."
            )
            return
        }
        var criteria = sortCriteria
        criteria[index].direction = direction
        setSortCriteria(criteria)
    }

    public func removeSortCriterion(_ field: Criterion.Field) {
        guard sortChoices.canRemove else {
            logger.info(
                "The sort has \(sortCriteria.count) criterion remaining. Skipping the request to remove \(String(reflecting: field))."
            )
            return
        }
        let criteria = sortCriteria.filter { $0.field != field }
        guard criteria.count != sortCriteria.count else {
            logger.info(
                "The sort lacks \(String(reflecting: field)). Skipping the removal."
            )
            return
        }
        setSortCriteria(criteria)
    }

    /// Cancel any in-flight rebuild and start a fresh one. The eager-load
    /// entry point (the session calls it at construction for albums) and
    /// the tail of `setSortCriteria`.
    public func startLoad() {
        reloadTask.replace { [weak self] in
            await self?.reload()
        }
    }

    /// Load the list the first time its mode is shown; a no-op afterward,
    /// so a remount that re-fires this finds a warm list and does nothing.
    /// Runs in the caller's task so SwiftUI cancellation applies.
    public func ensureLoaded() async {
        guard list == nil else {
            return
        }
        await reload()
    }

    private func reload() async {
        let criteria = sortCriteria
        let newList = makeList(criteria)
        await newList.load(replacing: list)
        guard !Task.isCancelled else {
            newList.cancel()
            return
        }
        let old = list
        shown = Shown(list: newList, sortCriteria: criteria)
        old?.cancel()
    }

    /// Uses the default for a missing or invalid preference, and logs a
    /// decoded preference whose fields cannot form a sort.
    private static func loadCriteria(
        defaults: UserDefaults,
        key: String,
        defaultCriterion: Criterion
    ) -> [Criterion] {
        guard let saved = defaults.decoded([Criterion].self, forKey: key)
        else {
            return [defaultCriterion]
        }
        guard !saved.isEmpty, Set(saved.map(\.field)).count == saved.count
        else {
            logger.error(
                "Saved sort criteria for \(key) are empty or repeat a field. Sorting by the default."
            )
            return [defaultCriterion]
        }
        return saved
    }
}
