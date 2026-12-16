import BaeKit
import Foundation
import Observation

/// The list History shows: everyone's plays or one person's, read live
/// through a `HistoryList` while History shows, from `show` to `cancel`. A
/// new choice of whose plays opens another list, and the store keeps the
/// list it had until the new one answers, so History keeps drawing the last
/// plays until the new ones arrive.
@MainActor
@Observable
public final class HistoryStore {
    /// The filter and live list on screen, with its first answers or error.
    public struct Shown {
        public let person: String?
        public let list: HistoryList
    }

    public private(set) var shown: Shown?

    public var list: HistoryList? { shown?.list }

    @ObservationIgnored
    private let library: Library
    @ObservationIgnored
    private let onError: (any Error) -> Void
    /// A list opened for a new choice that has not answered yet.
    private struct Opening {
        let list: HistoryList
        let task: Task<Void, Never>
    }

    @ObservationIgnored
    private var opening: Opening?

    public init(library: Library, onError: @escaping (any Error) -> Void) {
        self.library = library
        self.onError = onError
    }

    /// Show the plays of the person with member id `person`, or everyone's
    /// for `nil`. The view calls it when the choice changes.
    public func show(person: String?) {
        opening?.task.cancel()
        opening?.list.cancel()
        let newList = HistoryList(
            queries: library.historyList(person),
            onError: onError
        )
        newList.replace(list)
        let task = Task { [weak self] in
            guard !Task.isCancelled else { return }
            await newList.loadInitial()
            await newList.waitForAnswers()
            guard !Task.isCancelled, let self else { return }
            self.shown?.list.cancel()
            self.shown = Shown(person: person, list: newList)
            self.opening = nil
        }
        opening = Opening(list: newList, task: task)
    }

    /// End every read the store holds, once History no longer shows.
    public func cancel() {
        opening?.task.cancel()
        opening?.list.cancel()
        opening = nil
        shown?.list.cancel()
        shown = nil
    }
}
