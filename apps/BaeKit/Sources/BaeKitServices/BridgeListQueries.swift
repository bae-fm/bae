import BaeKit
import BaeKitStore
import Foundation
import os

private let logger = Logger.bae("ListReads")

extension BugReports {
    /// A list read's own rows or count, taken out of the enum its bridge
    /// component answers all of its lists in: nil when the read answered
    /// another list's. That is a bug in the bridge, which goes to this
    /// reporter, and the read fails with it.
    public func ownListAnswer<Answer>(
        _ answer: Answer?,
        operation: StaticString
    ) throws -> Answer {
        if let answer { return answer }
        throw logger.reportBug(
            operation: operation,
            detail: "the read answered another list's rows or count",
            to: self
        )
    }
}

/// Where a section of a person's page ends, as a delivery of its list's rows
/// says.
public enum PersonSectionEnd: Sendable, Equatable {
    /// The page shows the list's first `rows` rows.
    case shown(Int)
    /// An album or role section of `rows` albums.
    case listed(Int)
    /// An album or role section of `rows` albums, the library's and then the
    /// catalogs', with where the Discogs data notice under its whole list
    /// leads.
    case listedAlbums(Int, discogs: URL?)
    /// A membership section of `rows` people, with where its Discogs data
    /// notice leads.
    case members(Int, discogs: BridgeMembershipDiscogsPages)
}

/// One delivery of a list's view: the rows of the window core keeps around
/// the rows on screen, the first at position `start`.
public struct ListViewDelivery<Row: Sendable>: Sendable {
    /// The position of the first row.
    public let start: Int
    public let rows: [Row]
    /// How many rows further down the list the row the screen keeps on top is
    /// than in the delivery before.
    public let topRowMovedBy: Int
    /// Where the section of a person's page that the list is ends, which only
    /// the delivery of such a section's list says.
    public let sectionEnd: PersonSectionEnd?
    /// The play that filled the rows, which only the delivery of the upcoming
    /// tracks says.
    public let play: Int64?

    public init(
        start: Int,
        rows: [Row],
        topRowMovedBy: Int = 0,
        sectionEnd: PersonSectionEnd? = nil,
        play: Int64? = nil
    ) {
        self.start = start
        self.rows = rows
        self.topRowMovedBy = topRowMovedBy
        self.sectionEnd = sectionEnd
        self.play = play
    }

    /// The position after the last row.
    public var end: Int { start + rows.count }

    /// The row at list position `position`, or nil if the window doesn't
    /// hold it.
    public func row(at position: Int) -> Row? {
        let at = position - start
        return rows.indices.contains(at) ? rows[at] : nil
    }
}

/// One value of a list's view.
public struct ListViewAnswer<Row: Sendable>: Sendable {
    public let window: ListViewDelivery<Row>
    /// Runs as the list takes the window, so that what the view read beside
    /// the rows changes in the same turn as they do.
    public let taken: @MainActor @Sendable () -> Void

    public init(
        window: ListViewDelivery<Row>,
        taken: @escaping @MainActor @Sendable () -> Void = {}
    ) {
        self.window = window
        self.taken = taken
    }
}

/// A live read of one list's view: core keeps one window of the list around
/// the rows on screen, which `setVisible` reports, and moves and sizes it.
public struct ListViewQuery<Row: Sendable>: Sendable {
    public let setVisible: @Sendable (_ rows: BridgeRowsOnScreen) -> Void
    public let values: PulledValues<ListViewAnswer<Row>>
    /// Runs as the list opens the view, and returns what runs as the list
    /// drops it.
    public let opened:
        @MainActor @Sendable () -> @MainActor @Sendable () -> Void

    public init(
        setVisible: @escaping @Sendable (BridgeRowsOnScreen) -> Void,
        values: PulledValues<ListViewAnswer<Row>>,
        opened:
            @escaping @MainActor @Sendable () ->
            @MainActor @Sendable () ->
            Void = { {} }
    ) {
        self.setVisible = setVisible
        self.values = values
        self.opened = opened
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
    #if os(macOS)
        case importing(BridgeImportListCount)
    #endif

    /// What a count carries beside its numbers, for a fixed list.
    public enum Extra: Sendable, Equatable {
        case library(BridgeListCountExtra)
        case albums(BridgeAlbumsListCountExtra)
        case transfers(BridgeTransfersListCountExtra)
        #if os(macOS)
            /// The import list counts no items apart from its rows.
            case importing(
                narrowed: BridgeNarrowedCount?,
                tabs: BridgeTriageTabCounts
            )
        #endif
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
        #if os(macOS)
            case .importing(let narrowed, let tabs):
                self = .importing(
                    BridgeImportListCount(
                        rows: rows,
                        narrowed: narrowed,
                        tabs: tabs
                    )
                )
        #endif
        }
    }

    public var rows: UInt64 {
        switch self {
        case .library(let count): count.rows
        case .albums(let count): count.rows
        case .transfers(let count): count.rows
        case .upcoming(let tracks): tracks
        #if os(macOS)
            case .importing(let count): count.rows
        #endif
        }
    }

    public var items: UInt64 {
        switch self {
        case .library(let count): count.items
        case .albums(let count): count.items
        case .transfers(let count): count.items
        case .upcoming(let tracks): tracks
        #if os(macOS)
            case .importing(let count): count.rows
        #endif
        }
    }

    /// What the count of a list the handle reads carries; nil for any other
    /// list's count.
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

/// What the record of each list's window has beside its rows.
private protocol ListWindowRecord {
    var start: UInt64 { get }
    var topRowMovedBy: Int64 { get }
}

extension BridgeListView: ListWindowRecord {}
extension BridgeAlbumsListView: ListWindowRecord {}
extension BridgePersonListingView: ListWindowRecord {}
extension BridgePeopleListView: ListWindowRecord {}
extension BridgeTransfersListView: ListWindowRecord {}
extension BridgeUpcomingView: ListWindowRecord {}
#if os(macOS)
    extension BridgeImportListWindow: ListWindowRecord {}
#endif

/// The reads every list has: its view, opened with the rows on screen, and
/// its row count, each a live read.
public struct BridgeListQueries<Row: Sendable>: Sendable {
    public let view:
        @Sendable (_ rows: BridgeRowsOnScreen) throws -> ListViewQuery<Row>
    public let count: @Sendable () throws -> PulledValues<LibraryListCount>
    /// The album grid grouped by artist: each artist's heading with where its
    /// albums start. Other lists have none.
    public let sections:
        (@Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>)?

    public init(
        view:
            @escaping @Sendable (BridgeRowsOnScreen) throws ->
            ListViewQuery<Row>,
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

extension BridgeListQueries {
    /// The reads of `list` through `handle`, taking its rows out of the
    /// variant of `BridgeListRows` they come in; `rows` answers nil for
    /// another list's.
    public init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports,
        list: BridgeList,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )? =
            nil,
        rows: @escaping @Sendable (BridgeListRows) -> [Row]?
    ) {
        let operation: StaticString =
            switch list {
            case .history: "Read History"
            }
        self.init(
            unanswered: unanswered,
            subscribeView: {
                try handle.subscribeListView(list: list, rows: $0)
            },
            setVisible: { $0.setVisible(rows: $1) },
            rows: {
                try bugReporter.ownListAnswer(
                    rows($0.rows),
                    operation: operation
                )
            },
            count: {
                PulledValues(
                    try handle.subscribeListCount(list: list),
                    unanswered: unanswered
                ) { count in
                    let own =
                        switch (list, count.extra) {
                        case (.history, .history): true
                        case (.history, .none): false
                        }
                    return try bugReporter.ownListAnswer(
                        own ? LibraryListCount.library(count) : nil,
                        operation: operation
                    )
                }
            },
            sections: sections
        )
    }

    private init<View: PulledSubscription>(
        unanswered: UnansweredCount?,
        subscribeView: @escaping @Sendable (BridgeRowsOnScreen) throws -> View,
        setVisible: @escaping @Sendable (View, BridgeRowsOnScreen) -> Void,
        rows: @escaping @Sendable (View.Value) throws -> [Row],
        sectionEnd: @escaping @Sendable (View.Value) -> PersonSectionEnd? = {
            _ in nil
        },
        play: @escaping @Sendable (View.Value) -> Int64? = { _ in nil },
        opened:
            @escaping @MainActor @Sendable (View) ->
            @MainActor @Sendable () ->
            Void = { _ in {} },
        taken: @escaping @MainActor @Sendable (View.Value) -> Void = { _ in },
        count: @escaping @Sendable () throws -> PulledValues<LibraryListCount>,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )? = nil
    ) where View.Value: ListWindowRecord {
        self.init(
            view: { shown in
                let subscription = try subscribeView(shown)
                return ListViewQuery(
                    setVisible: {
                        setVisible(subscription, $0)
                    },
                    values: PulledValues(subscription, unanswered: unanswered) {
                        value in
                        ListViewAnswer(
                            window: ListViewDelivery(
                                start: Int(value.start),
                                rows: try rows(value),
                                topRowMovedBy: Int(value.topRowMovedBy),
                                sectionEnd: sectionEnd(value),
                                play: play(value)
                            ),
                            taken: { taken(value) }
                        )
                    },
                    opened: { opened(subscription) }
                )
            },
            count: count,
            sections: sections
        )
    }
}

#if os(macOS)
    extension BridgeListQueries where Row == BridgeImportListItem {
        /// The reads of the import list `list` under `request`.
        public init(
            importList list: ImportList,
            unanswered: UnansweredCount?,
            request: BridgeImportListRequest
        ) {
            self.init(
                unanswered: unanswered,
                subscribeView: {
                    try list.subscribeListView(
                        request: request,
                        rows: $0
                    )
                },
                setVisible: { $0.setVisible(rows: $1) },
                rows: { $0.rows },
                count: {
                    PulledValues(
                        try list.subscribeListCount(request: request),
                        unanswered: unanswered
                    ) {
                        LibraryListCount.importing($0)
                    }
                }
            )
        }
    }
#endif

extension ListViewDelivery: Equatable where Row: Equatable {}

extension BridgeListQueries {
    /// The reads of a people list as its view and count deliver them;
    /// `rows` answers nil for another list's.
    public init(
        people: BridgePeople,
        unanswered: UnansweredCount?,
        bugReporter: BugReports,
        list: BridgePeopleList,
        rows: @escaping @Sendable (BridgePeopleListRows) -> [Row]?
    ) {
        let operation: StaticString =
            switch list {
            case .composerPage: "Read the composer page"
            case .personSection: "Read a person's section"
            case .artistSearch: "Read the artist search"
            case .personMerge: "Read the merge finder"
            }
        self.init(
            unanswered: unanswered,
            subscribeView: {
                try people.subscribeListView(list: list, rows: $0)
            },
            setVisible: { $0.setVisible(rows: $1) },
            rows: {
                try bugReporter.ownListAnswer(
                    rows($0.rows),
                    operation: operation
                )
            },
            sectionEnd: { $0.rows.sectionEnd },
            count: {
                PulledValues(
                    try people.subscribeListCount(list: list),
                    unanswered: unanswered
                ) {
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
    /// The reads of the list of `section` of the page of `personId`, the
    /// library's items then what the catalogs list beyond them; `rows` answers
    /// nil for the other kind of section's rows.
    public init(
        listing section: BridgeCataloguedSection,
        of personId: String,
        people: BridgePeople,
        unanswered: UnansweredCount?,
        bugReporter: BugReports,
        rows: @escaping @Sendable (BridgeListedRows) -> [Row]?
    ) {
        self.init(
            unanswered: unanswered,
            subscribeView: {
                try people.subscribePersonListingView(
                    personId: personId,
                    section: section,
                    rows: $0
                )
            },
            setVisible: { $0.setVisible(rows: $1) },
            rows: {
                try bugReporter.ownListAnswer(
                    rows($0.rows),
                    operation: "Read a person's section"
                )
            },
            sectionEnd: { PersonSectionEnd($0.rows) },
            count: {
                PulledValues(
                    try people.subscribePersonListingCount(
                        personId: personId,
                        section: section
                    ),
                    unanswered: unanswered
                ) {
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
    /// The window and count of an album or browse list; `rows` answers nil
    /// for another list's. `opened` gets each view as the list opens it, and
    /// returns what runs as the list drops it; `taken` gets each of a view's
    /// values as the list takes its window.
    public init(
        albums: BridgeAlbums,
        unanswered: UnansweredCount?,
        bugReporter: BugReports,
        list: BridgeAlbumsList,
        sections: (
            @Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>
        )? = nil,
        opened:
            @escaping @MainActor @Sendable (AlbumsListViewSubscription) ->
            @MainActor @Sendable () -> Void = { _ in {} },
        taken:
            @escaping @MainActor @Sendable (BridgeAlbumsListView) -> Void = {
                _ in
            },
        rows: @escaping @Sendable (BridgeAlbumsListRows) -> [Row]?
    ) {
        let operation: StaticString =
            switch list {
            case .albumGrid: "Read the album grid"
            case .artists: "Read the artist list"
            case .composers: "Read the composer list"
            }
        self.init(
            unanswered: unanswered,
            subscribeView: {
                albums.subscribeListView(list: list, rows: $0)
            },
            setVisible: { $0.setVisible(rows: $1) },
            rows: {
                try bugReporter.ownListAnswer(
                    rows($0.rows),
                    operation: operation
                )
            },
            opened: opened,
            taken: taken,
            count: {
                PulledValues(
                    albums.subscribeListCount(list: list),
                    unanswered: unanswered
                ) { count in
                    let own =
                        switch (list, count.extra) {
                        case (.albumGrid, .albumGrid), (.artists, .none),
                            (.composers, .none):
                            true
                        case (.albumGrid, .none), (.artists, .albumGrid),
                            (.composers, .albumGrid):
                            false
                        }
                    return try bugReporter.ownListAnswer(
                        own ? LibraryListCount.albums(count) : nil,
                        operation: operation
                    )
                }
            },
            sections: sections
        )
    }
}

extension BridgeListQueries {
    /// The window and count of a transfers list; `rows` answers nil for
    /// another list's.
    public init(
        transfers: BridgeTransfers,
        unanswered: UnansweredCount?,
        bugReporter: BugReports,
        list: BridgeTransfersList,
        rows: @escaping @Sendable (BridgeTransfersListRows) -> [Row]?
    ) {
        let operation: StaticString =
            switch list {
            case .downloads: "Read the download list"
            case .storage: "Read the storage list"
            case .phoneReleases: "Read the release list"
            }
        self.init(
            unanswered: unanswered,
            subscribeView: {
                transfers.subscribeListView(list: list, rows: $0)
            },
            setVisible: { $0.setVisible(rows: $1) },
            rows: {
                try bugReporter.ownListAnswer(
                    rows($0.rows),
                    operation: operation
                )
            },
            count: {
                PulledValues(
                    transfers.subscribeListCount(list: list),
                    unanswered: unanswered
                ) { count in
                    let own =
                        switch (list, count.extra) {
                        case (.downloads, .none), (.storage, .storage),
                            (.phoneReleases, .storage):
                            true
                        case (.downloads, .storage), (.storage, .none),
                            (.phoneReleases, .none):
                            false
                        }
                    return try bugReporter.ownListAnswer(
                        own ? LibraryListCount.transfers(count) : nil,
                        operation: operation
                    )
                }
            }
        )
    }
}

extension BridgeListQueries where Row == BridgeQueueEntry {
    /// The window and count of the upcoming tracks, in the context lane's own
    /// order, or shuffled when `shuffled` is true.
    public init(
        playback: any BridgePlaybackProtocol,
        unanswered: UnansweredCount?,
        shuffled: Bool
    ) {
        self.init(
            unanswered: unanswered,
            subscribeView: {
                playback.subscribeUpcomingView(
                    shuffled: shuffled,
                    rows: $0
                )
            },
            setVisible: { $0.setVisible(rows: $1) },
            rows: { $0.rows },
            play: { $0.play },
            count: {
                PulledValues(
                    playback.subscribeUpcomingCount(shuffled: shuffled),
                    unanswered: unanswered
                ) {
                    LibraryListCount.upcoming($0)
                }
            }
        )
    }
}

extension PersonSectionEnd {
    /// Where a person's page ends a section whose list the catalogs add to.
    public init(_ rows: BridgeListedRows) {
        switch rows {
        case .albums(_, let count, let discogsPage):
            self = .listedAlbums(Int(count), discogs: discogsPage)
        case .works(_, let shown): self = .shown(Int(shown))
        }
    }
}

extension BridgePeopleListRows {
    /// Where the section of a person's page that has these rows ends; nil for
    /// the rows of a list that is no such section.
    fileprivate var sectionEnd: PersonSectionEnd? {
        switch self {
        case .albums(_, let count): .listed(Int(count))
        case .personMembers(_, let count, let discogsPages):
            .members(Int(count), discogs: discogsPages)
        case .personWorks(_, let shown): .shown(Int(shown))
        case .composerPage, .artistSearch, .personMerge, .workChildren: nil
        }
    }
}
