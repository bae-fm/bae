import BaeKit
import BaeKitServices
import Foundation
import OSLog
import Observation

private let logger = Logger.bae("BrowseListSlot")

/// A list a slot keeps open between mode switches: it reads its first rows
/// when asked, and stops reading when the slot replaces it.
@MainActor
public protocol WarmList: AnyObject {
    func replace(_ old: Self?)
    func loadInitial() async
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

    /// The list the slot shows, once its first rows have arrived. Its
    /// criteria differ from `sortCriteria` until the list the new criteria
    /// make replaces it.
    public private(set) var shown: Shown?
    /// The sort criteria the person chose, which the next list reads.
    public private(set) var sortCriteria: [Criterion]

    public var list: List? { shown?.list }

    private var reloadTask: Task<Void, Never>?

    private let defaults: UserDefaults
    private let defaultsKey: String
    private let makeList: ([Criterion]) -> List

    public init(
        defaults: UserDefaults = .standard,
        defaultsKey: String,
        defaultCriteria: [Criterion],
        makeList: @escaping ([Criterion]) -> List
    ) {
        self.defaults = defaults
        self.defaultsKey = defaultsKey
        self.makeList = makeList
        sortCriteria = Self.loadCriteria(
            defaults: defaults,
            key: defaultsKey,
            defaultCriteria: defaultCriteria
        )
    }

    /// Replace the sort criteria, persist them, and rebuild the list.
    public func setSortCriteria(_ criteria: [Criterion]) {
        sortCriteria = criteria
        defaults.setEncoded(criteria, forKey: defaultsKey)
        startLoad()
    }

    /// Apply an edit to the current criteria and reload when the sort changes.
    public func updateSortCriteria(_ edit: (inout [Criterion]) -> Void) {
        var edited = sortCriteria
        edit(&edited)
        guard edited != sortCriteria else { return }
        setSortCriteria(edited)
    }

    /// Cancel any in-flight rebuild and start a fresh one. The eager-load
    /// entry point (the session calls it at construction for albums) and
    /// the tail of `setSortCriteria`.
    public func startLoad() {
        reloadTask?.cancel()
        reloadTask = Task { [weak self] in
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
        newList.replace(list)
        await newList.loadInitial()
        guard !Task.isCancelled else {
            newList.cancel()
            return
        }
        let old = list
        shown = Shown(list: newList, sortCriteria: criteria)
        old?.cancel()
    }

    /// The saved criteria, or `defaultCriteria` when none are saved. A saved
    /// value that doesn't decode whole is logged by `decoded`, and one that
    /// holds no criterion here; either sorts by the default.
    private static func loadCriteria(
        defaults: UserDefaults,
        key: String,
        defaultCriteria: [Criterion]
    ) -> [Criterion] {
        guard let saved = defaults.decoded([Criterion].self, forKey: key)
        else {
            return defaultCriteria
        }
        guard !saved.isEmpty else {
            logger.error(
                "Saved sort criteria for \(key) are empty, sorting by the "
                    + "default"
            )
            return defaultCriteria
        }
        return saved
    }
}
