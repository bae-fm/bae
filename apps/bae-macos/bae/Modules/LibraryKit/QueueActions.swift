import AlbumGrid
import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import MacServices

/// Reads the tracks a choice of albums or tracks names and applies a queue
/// mutation, surfacing failures through the shared error path. Shared by the
/// queue's drops (`MacMainWindowContainer`) and the album grid's bulk menu
/// (`LibraryView`), so both take the same read-then-apply route.
@MainActor
public final class QueueActions {
    private let library: Library
    private let queue: Queue
    private let uiStore: UiStore

    public init(library: Library, queue: Queue, uiStore: UiStore) {
        self.library = library
        self.queue = queue
        self.uiStore = uiStore
    }

    /// Append the grid's albums `albumIds` to the end of the manual lane, in
    /// the grid's order under `order`.
    public func addAlbumsToQueue(_ albumIds: [String], order: AlbumGridOrder) {
        run(queue.addToQueue) { library in
            try await order.trackIds(
                of: [.albums(albumIds: albumIds)],
                in: library
            )
        }
    }

    /// Insert the grid's albums `albumIds` at the front of the manual lane, in
    /// the grid's order under `order`.
    public func addAlbumsNext(_ albumIds: [String], order: AlbumGridOrder) {
        run(queue.addNext) { library in
            try await order.trackIds(
                of: [.albums(albumIds: albumIds)],
                in: library
            )
        }
    }

    /// Insert what was dropped at `index` in the manual lane, as
    /// `DroppedTracks` reads it.
    public func insertDropped(
        _ dropped: [String],
        at index: Int,
        order: AlbumGridOrder
    ) {
        let insert = { [queue] (trackIds: [String]) in
            queue.insertInQueue(trackIds, UInt32(index))
        }
        run(insert) { library in
            try await DroppedTracks.trackIds(dropped, order: order, in: library)
        }
    }

    /// Append what was dropped to the end of the manual lane, as
    /// `insertDropped` reads it.
    public func addDropped(_ dropped: [String], order: AlbumGridOrder) {
        run(queue.addToQueue) { library in
            try await DroppedTracks.trackIds(dropped, order: order, in: library)
        }
    }

    /// Resolve tracks through `read` and apply them, surfacing a failure.
    private func run(
        _ apply: @escaping ([String]) -> Void,
        _ read: @escaping (Library) async throws -> [String]
    ) {
        let library = library
        let uiStore = uiStore
        UnansweredCommand.task(counting: library.unanswered) {
            do {
                apply(try await read(library))
            }
            catch {
                uiStore.showError(error)
            }
        }
    }
}

/// What a drop of tracks or albums carries, read as tracks.
public enum DroppedTracks {
    /// What each string of a drop names: an album drag's payload, a drag of
    /// several picked tracks, or else a dragged track's id.
    static func choices(_ dropped: [String]) throws -> [BridgeTrackChoice] {
        try dropped.map { payload in
            if let albumIds = AlbumDragPayload.albums(in: payload) {
                return .albums(albumIds: albumIds)
            }
            if let picked = try TrackDragPayload.tracks(in: payload) {
                return .picked(list: picked.list, trackIds: picked.trackIds)
            }
            return .track(trackId: payload)
        }
    }

    /// The tracks `dropped` names, the albums' in the grid's order under
    /// `order` and picked tracks in the order of the list they were picked
    /// in.
    @MainActor
    static func trackIds(
        _ dropped: [String],
        order: AlbumGridOrder,
        in library: Library
    ) async throws -> [String] {
        try await order.trackIds(of: choices(dropped), in: library)
    }

    /// Write the tracks `dropped` names, read as `trackIds` reads them, into
    /// a playlist through `write`, and show the error when reading or
    /// writing them fails.
    @MainActor
    public static func write(
        _ dropped: [String],
        order: AlbumGridOrder,
        library: Library,
        uiStore: UiStore,
        through write: (_ trackIds: [String]) async throws -> Void
    ) async {
        do {
            try await write(
                try await trackIds(dropped, order: order, in: library)
            )
        }
        catch {
            uiStore.showError(error)
        }
    }
}

/// The album grid's order: its sort, and whether it lists albums under each
/// of their artists. Core orders the albums picked in the grid by it.
public struct AlbumGridOrder: Sendable {
    let sort: [BridgeSortCriterion]
    let byArtist: Bool

    /// The order of the list the grid draws, which the person's last choice
    /// of order or grouping doesn't change until the grid draws it. Before the
    /// grid first draws a list, no one has picked an album in it, and this is
    /// the chosen order.
    @MainActor
    public init(session: LibraryBrowseSession) {
        if let drawn = session.albumGrid.drawnList {
            sort = drawn.sortCriteria
            byArtist = drawn.groupByArtist
        }
        else {
            sort = session.albums.sortCriteria
            byArtist = session.albumGrouping.byArtist
        }
    }

    /// The primary releases of the albums of `albumIds` the grid lists, in
    /// its order, read from core.
    public func releaseIds(_ albumIds: [String], in library: Library)
        async throws -> [String]
    {
        try await library.releaseIdsInBrowseOrder(sort, albumIds, byArtist)
    }

    /// The tracks `choices` name, the albums' in this order, read from core.
    func trackIds(of choices: [BridgeTrackChoice], in library: Library)
        async throws -> [String]
    {
        try await library.trackIdsOfChoices(choices, sort, byArtist)
    }
}
