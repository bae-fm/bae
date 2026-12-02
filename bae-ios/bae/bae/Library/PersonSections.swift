import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("PersonSections")

extension BridgePersonSectionKind {
    /// The section's name, which heads it on the page and on its own screen.
    var title: Text {
        switch self {
        case .albums: Text("Albums")
        case .works: Text("Works")
        case .members: Text("Members")
        case .memberOf: Text("Member of")
        case .role(let heading, _): Text(verbatim: heading.text)
        }
    }
}

/// The sections a person's page has, in the page's order, each a pinned
/// heading with the section's count over its first rows. A heading offers See
/// all when core says so, which opens the section whole.
struct PersonSections: View {
    let artistId: String
    let sections: [BridgePersonSection]

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        ForEach(sections, id: \.kind) { section in
            Section {
                PersonSectionRows(artistId: artistId, kind: section.kind, shown: Int(section.shown))
            } header: {
                IosListHeading(
                    section.kind.title,
                    pinned: true,
                    count: Int(section.count),
                    seeAll: section.showsSeeAll
                        ? { open(.personSection(artistId: artistId, kind: section.kind)) } : nil
                )
            }
        }
    }
}

/// One section whole, under its own screen: the section's name and the
/// person's, over every row of the section.
struct PersonSectionScreen: View {
    let artistId: String
    let kind: BridgePersonSectionKind
    let back: Text

    @Environment(Library.self)
    private var library

    var body: some View {
        DetailReadContainer(id: artistId, open: library.personReads.head) { state, retry in
            IosScreen(
                Text("\(kind.title) · \(personName(state))"),
                back: back
            ) {
                ScrollView {
                    switch state {
                    case .reading, .missing:
                        EmptyView()
                    case .failed(let error):
                        DetailReadFailure(
                            title: Text("Could not load this person"),
                            error: error,
                            retry: retry
                        )
                    case .read:
                        PersonSectionRows(artistId: artistId, kind: kind, shown: nil)
                    }
                }
            }
        }
    }

    private func personName(_ state: DetailReadState<BridgePersonHead>) -> String {
        if case .read(let head) = state {
            head.name
        }
        else {
            ""
        }
    }
}

/// The rows of one section of a person's page: the first `shown` of them, or
/// every row when `shown` is nil. A role's or the albums' rows are albums; the
/// works' rows are works with their parts beneath.
struct PersonSectionRows: View {
    let artistId: String
    let kind: BridgePersonSectionKind
    let shown: Int?

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        switch kind {
        case .works:
            PaginatedListContainer(key: artistId) {
                PaginatedList(
                    queries: library.personReads.works(artistId),
                    onError: { [messages] in messages.show($0) }
                )
            } content: { list in
                PersonWorkRows(list: list, works: shown)
            }
        case .members, .memberOf:
            PaginatedListContainer(key: kind) {
                PaginatedList(
                    queries: library.personReads.members(artistId, kind),
                    onError: { [messages] in messages.show($0) }
                )
            } content: { list in
                PersonMemberRows(list: list, limit: shown)
            }
        case .albums, .role:
            PaginatedListContainer(key: kind) {
                PaginatedList(
                    queries: library.personReads.albums(artistId, kind),
                    onError: { [messages] in messages.show($0) }
                )
            } content: { list in
                PersonAlbumRows(list: list, showsArtists: kind != .albums, limit: shown)
            }
        }
    }
}

/// The first `limit` rows of a section's list, or every row when `limit` is
/// nil, one under another, each drawn by `row` from the row read at its
/// position, which is nil while the list has not read it yet.
private struct PersonRowList<Row: Identifiable & Sendable & Equatable, RowView: View>: View
where Row.ID: Sendable {
    let list: PaginatedList<Row>
    let limit: Int?
    let row: (Row?, _ first: Bool) -> RowView

    init(
        list: PaginatedList<Row>,
        limit: Int?,
        @ViewBuilder row: @escaping (Row?, _ first: Bool) -> RowView
    ) {
        self.list = list
        self.limit = limit
        self.row = row
    }

    var body: some View {
        // The list's container lays its content over one another; a stack
        // sets the rows one under another.
        LazyVStack(alignment: .leading, spacing: 0) {
            ForEach(0..<min(list.positionCount, limit ?? .max), id: \.self) { position in
                row(list.row(at: position), position == 0)
                    .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                        await list.holdPage(containing: position)
                    }
            }
        }
    }
}

/// The people of a Members or Member of section, each a row with their
/// picture and name, and what they play when a catalog says, that opens their
/// page.
private struct PersonMemberRows: View {
    let list: PaginatedList<BridgePersonMember>
    let limit: Int?

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        PersonRowList(list: list, limit: limit) { member, first in
            if let member {
                IosLibraryRow(
                    title: member.name,
                    subtitle: member.instruments.isEmpty
                        ? nil : ListFormatter.localizedString(byJoining: member.instruments),
                    art: .picture(member.picture.map(ImageContent.libraryImage)),
                    first: first
                ) {
                    open(.artist(id: member.artistId))
                }
            }
            else {
                Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
            }
        }
    }
}

/// A section's albums, each a row that opens the album: the year, and for a
/// role's albums the artists that made them before it.
private struct PersonAlbumRows: View {
    let list: PaginatedList<BridgeAlbumAppearance>
    let showsArtists: Bool
    let limit: Int?

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        PersonRowList(list: list, limit: limit) { row, first in
            if let row {
                IosLibraryRow(
                    title: row.album.title,
                    subtitle: subtitle(row.album),
                    art: .cover(row.album.cover.map(ImageContent.libraryImage)),
                    first: first
                ) {
                    open(.album(id: row.album.id))
                }
            }
            else {
                Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
            }
        }
    }

    private func subtitle(_ album: BridgeAlbum) -> String? {
        let year = album.year.map { PressingText.year($0) }
        guard showsArtists else { return year }
        return [album.artistLine.text, year].compactMap { $0 }.joined(separator: ", ")
    }
}

/// The works section's rows, each work with its parts beneath it: every row
/// when `works` is nil, else the rows of the first `works` works.
private struct PersonWorkRows: View {
    let list: PaginatedList<BridgeComposerDetailRow>
    let works: Int?

    @Environment(\.openLibraryRoute)
    private var open
    @Environment(BugReports.self)
    private var bugReports
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            ForEach(0..<shownPositions, id: \.self) { position in
                row(list.row(at: position), first: position == 0)
                    .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                        await list.holdPage(containing: position)
                    }
            }
        }
    }

    /// How many rows the section draws: those before the first row of the
    /// work after the last one shown. A row not read yet counts as a part,
    /// so the rows after the shown works read before they are cut off.
    private var shownPositions: Int {
        guard let works else { return list.positionCount }
        var started = 0
        for position in 0..<list.positionCount {
            if let row = list.row(at: position), case .work(_, let part) = row.item, !part {
                started += 1
                if started > works { return position }
            }
        }
        return list.positionCount
    }

    @ViewBuilder
    private func row(_ row: BridgeComposerDetailRow?, first: Bool) -> some View {
        switch row?.item {
        case .work(let work, let part):
            IosLibraryRow(
                title: work.title,
                subtitle: work.composerNames,
                art: .cover(work.representativeCover.map(ImageContent.libraryImage)),
                part: part,
                first: first
            ) {
                open(.work(id: work.workId))
            }
        case nil:
            Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
        case .releaseCredit, .trackCredit:
            // The works section lists works alone; a credit row is a bug.
            Color.clear
                .frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
                .task {
                    bugReports.reportAndTell(
                        "show the works of a person",
                        detail: "the works section listed a row that is no work",
                        messages: messages,
                        logger: logger
                    )
                }
        }
    }
}
