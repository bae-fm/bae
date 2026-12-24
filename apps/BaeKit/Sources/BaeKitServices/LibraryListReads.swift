import BaeKit
import BaeKitStore
import Foundation

/// The reads of a library through `handle` whose lists take their own rows
/// out of an answer their bridge component shares, and report another list's
/// to `bugReporter`.
struct LibraryListReads {
    private let handle: any AppHandleProtocol
    private let unanswered: UnansweredCount?
    private let bugReporter: any BridgeBugReporter

    init(
        _ handle: any AppHandleProtocol,
        _ unanswered: UnansweredCount?,
        _ bugReporter: any BridgeBugReporter
    ) {
        self.handle = handle
        self.unanswered = unanswered
        self.bugReporter = bugReporter
    }

    /// The Storage Manager's reads.
    func storageManagerReads() -> StorageManagerReads {
        StorageManagerReads(
            handle: handle,
            unanswered: unanswered,
            bugReporter: bugReporter
        )
    }

    /// The reads of a person's page.
    func personReads() -> PersonReads {
        PersonReads(
            handle: handle,
            unanswered: unanswered,
            bugReporter: bugReporter
        )
    }

    /// The album list read through `handle`, under each sort and grouping
    /// asked for.
    func albumList()
        -> @Sendable ([BridgeSortCriterion], Bool) -> AlbumListQueries
    {
        let list: @Sendable ([BridgeSortCriterion], Bool) -> AlbumListQueries =
            {
                [handle, unanswered, bugReporter]
                sort,
                groupByArtist in
                var sections:
                    (
                        @Sendable () -> PulledValues<
                            [BridgeLibraryBrowseSection]
                        >
                    )?
                if groupByArtist {
                    sections = {
                        let read = handle.albums()
                            .subscribeAlbumSections(
                                sortCriteria: sort
                            )
                        return PulledValues<[BridgeLibraryBrowseSection]>(
                            read,
                            unanswered: unanswered
                        )
                    }
                }
                return AlbumListQueries { [sections] marks, groups in
                    BridgeListQueries<BridgeAlbumAppearance>(
                        albums: handle.albums(),
                        unanswered: unanswered,
                        bugReporter: bugReporter,
                        list: .albumGrid(
                            sort: sort,
                            groupByArtist: groupByArtist
                        ),
                        sections: sections,
                        opened: { view in
                            marks.opened { view.setMarkedCards(cards: $0) }
                        },
                        taken: {
                            marks.take($0.markedRows)
                            groups.take($0.groups)
                        },
                        rows: Self.albumRows
                    )
                }
            }
        return list
    }

    /// The album grid's rows, including the other credits of grouped albums.
    private static func albumRows(
        _ rows: BridgeAlbumsListRows
    ) -> [BridgeAlbumAppearance]? {
        guard case .albums(let appearances) = rows else { return nil }
        return appearances
    }

    /// The composer list under each sort asked for, read through `handle`.
    func composerList()
        -> @Sendable ([BridgeComposerSortCriterion]) -> BridgeListQueries<
            BridgeComposerSummary
        >
    {
        { [handle, unanswered, bugReporter] sort in
            BridgeListQueries(
                albums: handle.albums(),
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .composers(sort: sort),
                rows: Self.composerRows
            )
        }
    }

    /// The artist list under each sort asked for, read through `handle`.
    func artistList()
        -> @Sendable ([BridgeArtistSortCriterion]) -> BridgeListQueries<
            BridgeArtistSummary
        >
    {
        { [handle, unanswered, bugReporter] sort in
            BridgeListQueries(
                albums: handle.albums(),
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .artists(sort: sort),
                rows: Self.artistRows
            )
        }
    }

    /// Opens, through `handle`, the list of artists that match each text
    /// the person types into an artist picker.
    func artistSearch() -> ArtistSearchOpener {
        { [handle, unanswered, bugReporter] text in
            BridgeListQueries(
                people: handle.people(),
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .artistSearch(text: text),
                rows: Self.artistSearchRows
            )
        }
    }

    /// History's plays, everyone's or one person's, read through
    /// `handle`.
    func historyList()
        -> @Sendable (String?) -> BridgeListQueries<BridgeHistoryPlay>
    {
        { [handle, unanswered, bugReporter] person in
            BridgeListQueries(
                handle: handle,
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .history(member: person),
                rows: Self.historyRows
            )
        }
    }

    private static func historyRows(
        _ rows: BridgeListRows
    ) -> [BridgeHistoryPlay]? {
        guard case .history(let rows) = rows else { return nil }
        return rows
    }

    private static func composerRows(
        _ rows: BridgeAlbumsListRows
    ) -> [BridgeComposerSummary]? {
        guard case .composers(let rows) = rows else { return nil }
        return rows
    }

    private static func artistRows(
        _ rows: BridgeAlbumsListRows
    ) -> [BridgeArtistSummary]? {
        guard case .artists(let rows) = rows else { return nil }
        return rows
    }

    private static func artistSearchRows(
        _ rows: BridgePeopleListRows
    ) -> [BridgeArtistSearchResult]? {
        guard case .artistSearch(let rows) = rows else { return nil }
        return rows
    }
}
