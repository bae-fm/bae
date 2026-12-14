import BaeKit
import BaeKitStore
import Foundation

/// One delivery of a list's view: the rows of the window core keeps around
/// the rows on screen, the first at position `start`.
public struct ListViewDelivery<Row: Sendable>: Sendable {
    /// The position of the first row.
    public let start: Int
    public let rows: [Row]

    public init(start: Int, rows: [Row]) {
        self.start = start
        self.rows = rows
    }

    /// The row at list position `position`, or nil if the window doesn't
    /// hold it.
    public func row(at position: Int) -> Row? {
        let at = position - start
        return rows.indices.contains(at) ? rows[at] : nil
    }
}

/// A live read of one list's view: core keeps one window of the list around
/// the rows on screen, which `setVisible` reports, and moves and sizes it.
public struct ListViewQuery<Row: Sendable>: Sendable {
    public let setVisible: @Sendable (_ first: UInt64, _ last: UInt64) -> Void
    public let values: PulledValues<ListViewDelivery<Row>>

    public init(
        setVisible: @escaping @Sendable (UInt64, UInt64) -> Void,
        values: PulledValues<ListViewDelivery<Row>>
    ) {
        self.setVisible = setVisible
        self.values = values
    }
}

/// One delivery of a list's count, as the bridge component that reads the
/// list delivers it.
public enum LibraryListCount: Sendable, Equatable {
    case library(BridgeListCount)
    case albums(BridgeAlbumsListCount)
    case transfers(BridgeTransfersListCount)
    /// The upcoming tracks' count, each row one track.
    case upcoming(UInt64)

    /// What a count carries beside its numbers, for a fixed list.
    public enum Extra: Sendable, Equatable {
        case library(BridgeListCountExtra)
        case albums(BridgeAlbumsListCountExtra)
        case transfers(BridgeTransfersListCountExtra)
    }

    public init(rows: UInt64, items: UInt64, extra: Extra) {
        switch extra {
        case .library(let extra):
            self = .library(
                BridgeListCount(rows: rows, items: items, extra: extra)
            )
        case .albums(let extra):
            self = .albums(
                BridgeAlbumsListCount(rows: rows, items: items, extra: extra)
            )
        case .transfers(let extra):
            self = .transfers(
                BridgeTransfersListCount(
                    rows: rows,
                    items: items,
                    extra: extra
                )
            )
        }
    }

    public var rows: UInt64 {
        switch self {
        case .library(let count): count.rows
        case .albums(let count): count.rows
        case .transfers(let count): count.rows
        case .upcoming(let tracks): tracks
        }
    }

    public var items: UInt64 {
        switch self {
        case .library(let count): count.items
        case .albums(let count): count.items
        case .transfers(let count): count.items
        case .upcoming(let tracks): tracks
        }
    }

    /// What the count of a list the handle reads carries; nil for an album
    /// or browse list's count.
    public var extra: BridgeListCountExtra? {
        guard case .library(let count) = self else { return nil }
        return count.extra
    }

    /// What an album or browse list's count carries; nil for any other
    /// list's count.
    public var albumExtra: BridgeAlbumsListCountExtra? {
        guard case .albums(let count) = self else { return nil }
        return count.extra
    }

    /// What a transfers list's count carries; nil for any other list's count.
    public var transferExtra: BridgeTransfersListCountExtra? {
        guard case .transfers(let count) = self else { return nil }
        return count.extra
    }
}

/// The reads every list has: its view, opened with the rows on screen, and
/// its row count, each a live read.
public struct BridgeListQueries<Row: Sendable>: Sendable {
    public let view:
        @Sendable (_ first: UInt64, _ last: UInt64) throws -> ListViewQuery<Row>
    public let count: @Sendable () throws -> PulledValues<LibraryListCount>
    /// The album grid grouped by artist: each artist's heading with where its
    /// albums start. Other lists have none.
    public let sections:
        (@Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>)?

    public init(
        view:
            @escaping @Sendable (UInt64, UInt64) throws -> ListViewQuery<Row>,
        count: @escaping @Sendable () throws -> PulledValues<LibraryListCount>,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )? = nil
    ) {
        self.view = view
        self.count = count
        self.sections = sections
    }
}

/// The two list calls, which `AppHandle` and, on the desktop, the import
/// list both make.
protocol ListCalls: Sendable {
    func subscribeListView(first: UInt64, last: UInt64) throws
        -> ListViewSubscription
    func subscribeListCount() throws -> ListCountSubscription
}

extension AppHandleProtocol {
    /// The calls of `list`, as `ListCalls` makes them.
    func calls(of list: BridgeList) -> any ListCalls {
        AppHandleListCalls(handle: self, list: list)
    }
}

private struct AppHandleListCalls: ListCalls {
    let handle: any AppHandleProtocol
    let list: BridgeList

    func subscribeListView(first: UInt64, last: UInt64) throws
        -> ListViewSubscription
    {
        try handle.subscribeListView(list: list, first: first, last: last)
    }

    func subscribeListCount() throws -> ListCountSubscription {
        try handle.subscribeListCount(list: list)
    }
}

extension BridgeListQueries {
    /// The reads of `list` through `handle`, taking its rows out of the
    /// variant of `BridgeListRows` they come in.
    public init(
        handle: any AppHandleProtocol,
        list: BridgeList,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )? =
            nil,
        rows: @escaping @Sendable (BridgeListRows) -> [Row]
    ) {
        self.init(
            calls: handle.calls(of: list),
            sections: sections,
            rows: rows
        )
    }

    fileprivate init(
        calls: any ListCalls,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )?,
        rows: @escaping @Sendable (BridgeListRows) -> [Row]
    ) {
        self.init(
            subscribeView: { try calls.subscribeListView(first: $0, last: $1) },
            setVisible: { $0.setVisible(first: $1, last: $2) },
            start: { $0.start },
            rows: { rows($0.rows) },
            count: {
                PulledValues(try calls.subscribeListCount()) {
                    LibraryListCount.library($0)
                }
            },
            sections: sections
        )
    }

    private init<View: PulledSubscription>(
        subscribeView: @escaping @Sendable (UInt64, UInt64) throws -> View,
        setVisible: @escaping @Sendable (View, UInt64, UInt64) -> Void,
        start: @escaping @Sendable (View.Value) -> UInt64,
        rows: @escaping @Sendable (View.Value) -> [Row],
        count: @escaping @Sendable () throws -> PulledValues<LibraryListCount>,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )? = nil
    ) {
        self.init(
            view: { first, last in
                let subscription = try subscribeView(first, last)
                return ListViewQuery(
                    setVisible: {
                        setVisible(subscription, $0, $1)
                    },
                    values: PulledValues(subscription) { value in
                        ListViewDelivery(
                            start: Int(start(value)),
                            rows: rows(value)
                        )
                    }
                )
            },
            count: count,
            sections: sections
        )
    }
}

#if os(macOS)
    /// The calls of the import list under `request`.
    private struct ImportListCalls: ListCalls {
        let list: ImportList
        let request: BridgeImportListRequest

        func subscribeListView(first: UInt64, last: UInt64) throws
            -> ListViewSubscription
        {
            try list.subscribeListView(
                request: request,
                first: first,
                last: last
            )
        }

        func subscribeListCount() throws -> ListCountSubscription {
            try list.subscribeListCount(request: request)
        }
    }

    extension BridgeListQueries {
        /// The reads of the import list `list` under `request`.
        public init(
            importList list: ImportList,
            request: BridgeImportListRequest,
            rows: @escaping @Sendable (BridgeListRows) -> [Row]
        ) {
            self.init(
                calls: ImportListCalls(list: list, request: request),
                sections: nil,
                rows: rows
            )
        }
    }
#endif

extension ListViewDelivery: Equatable where Row: Equatable {}

extension BridgeListQueries {
    /// The reads of a people list as its view and count deliver them.
    public init(
        people: BridgePeople,
        list: BridgePeopleList,
        rows: @escaping @Sendable (BridgePeopleListRows) -> [Row]
    ) {
        self.init(
            subscribeView: {
                try people.subscribeListView(list: list, first: $0, last: $1)
            },
            setVisible: { $0.setVisible(first: $1, last: $2) },
            start: { $0.start },
            rows: { rows($0.rows) },
            count: {
                PulledValues(try people.subscribeListCount(list: list)) {
                    LibraryListCount(
                        rows: $0.rows,
                        items: $0.items,
                        extra: .library(.none)
                    )
                }
            }
        )
    }
}

extension BridgeListQueries {
    /// The window and count of an album or browse list.
    public init(
        albums: BridgeAlbums,
        list: BridgeAlbumsList,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )? = nil,
        rows: @escaping @Sendable (BridgeAlbumsListRows) -> [Row]
    ) {
        self.init(
            subscribeView: {
                albums.subscribeListView(list: list, first: $0, last: $1)
            },
            setVisible: { $0.setVisible(first: $1, last: $2) },
            start: { $0.start },
            rows: { rows($0.rows) },
            count: {
                PulledValues(albums.subscribeListCount(list: list)) {
                    LibraryListCount.albums($0)
                }
            },
            sections: sections
        )
    }
}

extension BridgeListQueries {
    /// The window and count of a transfers list.
    public init(
        transfers: BridgeTransfers,
        list: BridgeTransfersList,
        rows: @escaping @Sendable (BridgeTransfersListRows) -> [Row]
    ) {
        self.init(
            subscribeView: {
                transfers.subscribeListView(list: list, first: $0, last: $1)
            },
            setVisible: { $0.setVisible(first: $1, last: $2) },
            start: { $0.start },
            rows: { rows($0.rows) },
            count: {
                PulledValues(transfers.subscribeListCount(list: list)) {
                    LibraryListCount.transfers($0)
                }
            }
        )
    }
}

extension BridgeListQueries where Row == BridgeQueueEntry {
    /// The window and count of the upcoming tracks, in the context lane's own
    /// order, or shuffled when `shuffled` is true.
    public init(playback: any BridgePlaybackProtocol, shuffled: Bool) {
        self.init(
            subscribeView: {
                playback.subscribeUpcomingView(
                    shuffled: shuffled,
                    first: $0,
                    last: $1
                )
            },
            setVisible: { $0.setVisible(first: $1, last: $2) },
            start: { $0.start },
            rows: { $0.rows },
            count: {
                PulledValues(
                    playback.subscribeUpcomingCount(shuffled: shuffled)
                ) {
                    LibraryListCount.upcoming($0)
                }
            }
        )
    }
}
