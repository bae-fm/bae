import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

@testable import baeTestSupport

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
        BridgeListView(
            start: 0,
            rows: .searchAlbums(rows: []),
            topRowMovedBy: 0
        )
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
        BridgeAlbumsListView(
            start: 0,
            rows: .artists(rows: []),
            markedRows: [],
            groups: [],
            topRowMovedBy: 0
        )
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
        rows: BridgeRowsOnScreen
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
        BridgePeopleListView(
            start: 0,
            rows: .composerPage(rows: []),
            topRowMovedBy: 0
        )
    }
}

/// The view of a section's list with what the catalogs list, which answers
/// `answered`.
private final class OtherListingView: PersonListingViewSubscription,
    @unchecked Sendable
{
    private let answered: BridgeListedRows

    init(_ answered: BridgeListedRows) {
        self.answered = answered
        super.init(noHandle: PersonListingViewSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init(_:)")
    }

    override func next() async throws -> BridgePersonListingView {
        BridgePersonListingView(start: 0, rows: answered, topRowMovedBy: 0)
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
        rows: BridgeRowsOnScreen
    ) throws -> PeopleListViewSubscription {
        OtherPeopleView()
    }

    /// Answers the rows of the other kind of section.
    override func subscribePersonListingView(
        personId: String,
        section: BridgeCataloguedSection,
        rows: BridgeRowsOnScreen
    ) throws -> PersonListingViewSubscription {
        OtherListingView(
            section == .works
                ? .albums(rows: [], count: 0, discogsPage: nil)
                : .works(rows: [], shown: 0)
        )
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
        BridgeTransfersListView(
            start: 0,
            rows: .downloads(rows: []),
            topRowMovedBy: 0
        )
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
        rows: BridgeRowsOnScreen
    ) -> TransfersListViewSubscription {
        OtherTransfersView()
    }

    override func subscribeListCount(list: BridgeTransfersList)
        -> TransfersListCountSubscription
    {
        OtherTransfersCount()
    }
}

/// The Storage Manager's own rows, answered once.
private final class StorageView: TransfersListViewSubscription,
    @unchecked Sendable
{
    private let answers = ImportFeed<BridgeTransfersListView>()

    init() {
        super.init(noHandle: TransfersListViewSubscription.NoHandle())
        answers.emit(
            BridgeTransfersListView(
                start: 0,
                rows: .storage(rows: []),
                topRowMovedBy: 0
            )
        )
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeTransfersListView {
        try await answers.next()
    }

    override func setVisible(rows: BridgeRowsOnScreen) {}

    override func cancel() async throws {}
}

/// A count of the Storage Manager's list without its total size, answered
/// once.
private final class CountWithoutTotal: TransfersListCountSubscription,
    @unchecked Sendable
{
    private let answers = ImportFeed<BridgeTransfersListCount>()

    init() {
        super.init(noHandle: TransfersListCountSubscription.NoHandle())
        answers.emit(
            BridgeTransfersListCount(rows: 0, items: 0, extra: .none)
        )
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeTransfersListCount {
        try await answers.next()
    }

    override func cancel() async throws {}
}

/// The transfers whose Storage Manager list counts without its total size.
private final class TransfersWithoutTotal: BridgeTransfers,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: BridgeTransfers.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func subscribeListView(
        list: BridgeTransfersList,
        rows: BridgeRowsOnScreen
    ) -> TransfersListViewSubscription {
        StorageView()
    }

    override func subscribeListCount(list: BridgeTransfersList)
        -> TransfersListCountSubscription
    {
        CountWithoutTotal()
    }
}

/// A handle-less `AppHandle` each of whose list reads answers another list's.
private final class OtherListsHandle: AppHandle, @unchecked Sendable {
    init() {
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func subscribeListView(
        list: BridgeList,
        rows: BridgeRowsOnScreen
    ) throws -> ListViewSubscription {
        OtherHistoryView()
    }

    override func subscribeListCount(list: BridgeList) throws
        -> ListCountSubscription
    {
        OtherHistoryCount()
    }

    override func albums() -> BridgeAlbums {
        OtherAlbums()
    }

    override func people() -> BridgePeople {
        OtherPeople()
    }

    override func transfers() -> BridgeTransfers {
        OtherTransfers()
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
    private let bugs = RecordingBugReporter()

    /// The reads of a library over the handle whose lists answer other
    /// lists'.
    private var library: Library {
        Library(
            handle: OtherListsHandle(),
            unanswered: nil,
            bugReporter: BugReports(bugs)
        )
    }

    /// The list's view and its count both fail, each reported under
    /// `operation`.
    private func expectBothReadsRefused<Row>(
        of queries: BridgeListQueries<Row>,
        as operation: String
    ) async throws {
        let view =
            try queries.view(
                BridgeRowsOnScreen(first: 0, last: 1, keepsTopRow: false)
            )
            .values
        #expect(await failsAsABug(view))
        let count = try queries.count()
        #expect(await failsAsABug(count))
        #expect(bugs.operations == [operation, operation])
    }

    @Test("History's rows and count are refused")
    func history() async throws {
        try await expectBothReadsRefused(
            of: library.historyList(nil),
            as: "Read History"
        )
    }

    @Test("An albums list's rows and count are refused")
    func albums() async throws {
        try await expectBothReadsRefused(
            of: library.albumList([], false)
                .reading(AlbumCardMarks(), AlbumWindowGroups()),
            as: "Read the album grid"
        )
    }

    @Test("A transfers list's rows and count are refused")
    func transfers() async throws {
        try await expectBothReadsRefused(
            of: library.storageManagerReads.storageList(
                BridgeStorageSort(field: .albumTitle, direction: .ascending),
                .all,
                ""
            ),
            as: "Read the storage list"
        )
    }

    @Test("A people list's rows are refused")
    func people() async throws {
        let view = try library.artistSearch("")
            .view(BridgeRowsOnScreen(first: 0, last: 1, keepsTopRow: false))
            .values
        #expect(await failsAsABug(view))
        #expect(bugs.operations == ["Read the artist search"])
    }

    /// A section refuses the rows of another list, and a section of albums or
    /// of works refuses the other's rows.
    @Test(
        "A person's section refuses rows that aren't its own",
        arguments: ["albums", "members", "works"]
    )
    func personSection(section: String) async throws {
        let reads = PersonReads(
            handle: OtherListsHandle(),
            unanswered: nil,
            bugReporter: BugReports(bugs)
        )
        let shown = BridgeRowsOnScreen(first: 0, last: 1, keepsTopRow: false)
        let refused =
            switch section {
            case "albums":
                await failsAsABug(
                    try reads.listedAlbums("person", .albums).view(shown).values
                )
            case "members":
                await failsAsABug(
                    try reads.members("person", .members).view(shown).values
                )
            default:
                await failsAsABug(
                    try reads.listedWorks("person").view(shown).values
                )
            }

        #expect(refused)
        #expect(bugs.operations == ["Read a person's section"])
    }

    @Test("A release list's count without its total size is refused")
    func releaseCount() async throws {
        let queries = BridgeListQueries<BridgePhoneReleaseRow>(
            transfers: OtherTransfers(),
            unanswered: nil,
            bugReporter: BugReports(bugs),
            list: .phoneReleases(filter: .all)
        ) { rows in
            guard case .phoneReleases(let releases) = rows else { return nil }
            return releases
        }

        let count = try queries.count()

        #expect(await failsAsABug(count))
        #expect(bugs.operations == ["Read the release list"])
    }

    @Test("A count without its total size shows as the list's failed read")
    func aCountWithoutItsTotalShowsAsFailed() async {
        let list = StorageList(
            queries: BridgeListQueries(
                transfers: TransfersWithoutTotal(),
                unanswered: nil,
                bugReporter: BugReports(bugs),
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
            },
            onError: { Issue.record($0) }
        )
        defer { list.cancel() }

        await list.loadInitial()
        await list.waitForAnswers()

        #expect(list.initialLoadError != nil)
        #expect(list.totalSize == nil)
        #expect(bugs.operations == ["Read the storage list"])
    }

    @Test("a list takes its own rows with no report")
    func aListTakesItsOwnRowsWithoutAReport() throws {
        let rows: [BridgeStorageRow]? = []

        let taken = try BugReports(bugs)
            .ownListAnswer(rows, operation: "Read a list")

        #expect(taken.isEmpty)
        #expect(bugs.operations.isEmpty)
    }
}
