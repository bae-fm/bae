import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

// Handle-less bridge objects whose list reads answer another list's rows and
// counts.

private final class OtherHistoryView: ListViewSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: ListViewSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeListView {
        BridgeListView(start: 0, rows: .searchAlbums(rows: []))
    }
}

private final class OtherHistoryCount: ListCountSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: ListCountSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeListCount {
        BridgeListCount(rows: 0, items: 0, extra: .none)
    }
}

private final class OtherHistoryHandle: AppHandle, @unchecked Sendable {
    init() {
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func subscribeListView(
        list: BridgeList,
        first: UInt64,
        last: UInt64
    ) throws -> ListViewSubscription {
        OtherHistoryView()
    }

    override func subscribeListCount(list: BridgeList) throws
        -> ListCountSubscription
    {
        OtherHistoryCount()
    }
}

private final class OtherAlbumsView: AlbumsListViewSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: AlbumsListViewSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeAlbumsListView {
        BridgeAlbumsListView(start: 0, rows: .artists(rows: []))
    }
}

private final class OtherAlbumsCount: AlbumsListCountSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: AlbumsListCountSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeAlbumsListCount {
        BridgeAlbumsListCount(rows: 0, items: 0, extra: .none)
    }
}

private final class OtherAlbums: BridgeAlbums, @unchecked Sendable {
    init() {
        super.init(noHandle: BridgeAlbums.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func subscribeListView(
        list: BridgeAlbumsList,
        first: UInt64,
        last: UInt64
    ) -> AlbumsListViewSubscription {
        OtherAlbumsView()
    }

    override func subscribeListCount(list: BridgeAlbumsList)
        -> AlbumsListCountSubscription
    {
        OtherAlbumsCount()
    }
}

private final class OtherPeopleView: PeopleListViewSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: PeopleListViewSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgePeopleListView {
        BridgePeopleListView(start: 0, rows: .composerPage(rows: []))
    }
}

private final class OtherPeople: BridgePeople, @unchecked Sendable {
    init() {
        super.init(noHandle: BridgePeople.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func subscribeListView(
        list: BridgePeopleList,
        first: UInt64,
        last: UInt64
    ) throws -> PeopleListViewSubscription {
        OtherPeopleView()
    }
}

private final class OtherTransfersView: TransfersListViewSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: TransfersListViewSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeTransfersListView {
        BridgeTransfersListView(start: 0, rows: .downloads(rows: []))
    }
}

private final class OtherTransfersCount: TransfersListCountSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: TransfersListCountSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeTransfersListCount {
        BridgeTransfersListCount(rows: 0, items: 0, extra: .none)
    }
}

private final class OtherTransfers: BridgeTransfers, @unchecked Sendable {
    init() {
        super.init(noHandle: BridgeTransfers.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func subscribeListView(
        list: BridgeTransfersList,
        first: UInt64,
        last: UInt64
    ) -> TransfersListViewSubscription {
        OtherTransfersView()
    }

    override func subscribeListCount(list: BridgeTransfersList)
        -> TransfersListCountSubscription
    {
        OtherTransfersCount()
    }
}

/// Whether the next pull of `read` fails as a bug of bae's own.
private func failsAsABug<Value>(_ read: PulledValues<Value>) async -> Bool {
    do {
        _ = try await read.next()
        return false
    }
    catch {
        return (error as? BridgeError)?.isBug == true
    }
}

@MainActor
@Suite("A list read of another list's answer")
struct ListReadBugTests {
    /// The list's view and its count both fail, each reported under
    /// `operation`.
    private func expectBothReadsRefused<Row>(
        of queries: BridgeListQueries<Row>,
        reportedTo bugs: RecordingBugReporter,
        as operation: String
    ) async throws {
        let view = try queries.view(0, 1).values
        #expect(await failsAsABug(view))
        let count = try queries.count()
        #expect(await failsAsABug(count))
        #expect(bugs.operations == [operation, operation])
    }

    @Test("History's rows and count are refused")
    func history() async throws {
        let bugs = RecordingBugReporter()
        let queries = BridgeListQueries<BridgeHistoryPlay>(
            handle: OtherHistoryHandle(),
            unanswered: nil,
            bugReporter: bugs,
            list: .history(member: nil)
        ) { rows in
            guard case .history(let plays) = rows else { return nil }
            return plays
        }
        try await expectBothReadsRefused(
            of: queries,
            reportedTo: bugs,
            as: "Read History"
        )
    }

    @Test("An albums list's rows and count are refused")
    func albums() async throws {
        let bugs = RecordingBugReporter()
        let queries = BridgeListQueries<BridgeAlbumAppearance>(
            albums: OtherAlbums(),
            unanswered: nil,
            bugReporter: bugs,
            list: .albumGrid(sort: [], groupByArtist: false)
        ) { rows in
            guard case .albums(let albums) = rows else { return nil }
            return albums
        }
        try await expectBothReadsRefused(
            of: queries,
            reportedTo: bugs,
            as: "Read the album grid"
        )
    }

    @Test("A transfers list's rows and count are refused")
    func transfers() async throws {
        let bugs = RecordingBugReporter()
        let queries = BridgeListQueries<BridgeStorageRow>(
            transfers: OtherTransfers(),
            unanswered: nil,
            bugReporter: bugs,
            list: .storage(
                sort: BridgeStorageSort(
                    field: .albumTitle,
                    direction: .ascending
                ),
                filter: .all,
                search: ""
            )
        ) { rows in
            guard case .storage(let releases) = rows else { return nil }
            return releases
        }
        try await expectBothReadsRefused(
            of: queries,
            reportedTo: bugs,
            as: "Read the storage list"
        )
    }

    @Test("A people list's rows are refused")
    func people() async throws {
        let bugs = RecordingBugReporter()
        let queries = BridgeListQueries<BridgeArtistSearchResult>(
            people: OtherPeople(),
            unanswered: nil,
            bugReporter: bugs,
            list: .artistSearch(text: "")
        ) { rows in
            guard case .artistSearch(let artists) = rows else { return nil }
            return artists
        }
        let view = try queries.view(0, 1).values
        #expect(await failsAsABug(view))
        #expect(bugs.operations == ["Read the artist search"])
    }
}
