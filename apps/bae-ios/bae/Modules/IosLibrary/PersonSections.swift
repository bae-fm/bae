import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The sections a person's page has, in the page's order, each a pinned
/// heading with the section's count over its first rows. A heading offers See
/// all when core says so, which opens the section whole.
struct PersonSections: View {
    @CountsBody(PersonSections.self)
    private var countsBody

    let personId: String
    let sections: [BridgePersonSection]

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        ForEach(sections, id: \.kind) { section in
            Section {
                PersonSectionRows(personId: personId, kind: section.kind, preview: section)
            } header: {
                IosListHeading(
                    Text(verbatim: section.kind.title),
                    pinned: true,
                    count: Int(section.count),
                    seeAll: section.showsSeeAll
                        ? { open(.personSection(personId: personId, kind: section.kind)) } : nil
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// One section whole, under its own screen: the section's name and the
/// person's, over every row of the section.
public struct PersonSectionScreen: View {
    @CountsBody(PersonSectionScreen.self)
    private var countsBody

    let personId: String
    let kind: BridgePersonSectionKind
    let back: Text

    public init(
        personId: String,
        kind: BridgePersonSectionKind,
        back: Text
    ) {
        self.personId = personId
        self.kind = kind
        self.back = back
    }

    @Environment(Library.self)
    private var library

    public var body: some View {
        DetailReadContainer(id: personId, open: library.personReads.head) { state, retry in
            IosScreen(title(state), back: back) {
                // The line that the person is gone is centred on the screen,
                // so it takes the place of the scroll view.
                if case .missing = state {
                    PersonUnavailable()
                }
                else {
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
                            PersonSectionRows(personId: personId, kind: kind, preview: nil)
                        }
                    }
                    .keepsTopRowOfLists()
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// The section's name, and the person's once the read has one.
    private func title(_ state: DetailReadState<BridgePersonHead>) -> Text {
        if case .read(let head) = state {
            Text("\(kind.title) · \(head.name)")
        }
        else {
            Text(verbatim: kind.title)
        }
    }
}

/// The rows of one section of a person's page: the first ones, as far as the
/// page shows the section `preview`, or every row when `preview` is nil. A
/// role's or the albums' rows are albums; the works' rows are works with their
/// parts beneath.
struct PersonSectionRows: View {
    @CountsBody(PersonSectionRows.self)
    private var countsBody

    let personId: String
    let kind: BridgePersonSectionKind
    let preview: BridgePersonSection?

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            switch kind {
            case .works:
                PaginatedListContainer(key: personId) {
                    PaginatedList(
                        queries: library.personReads.works(personId),
                        onError: { [messages] in messages.show($0) }
                    )
                } content: { list in
                    PersonWorkRows(list: list, preview: preview)
                }
            case .members, .memberOf:
                PaginatedListContainer(key: kind) {
                    PaginatedList(
                        queries: library.personReads.members(personId, kind),
                        onError: { [messages] in messages.show($0) }
                    )
                } content: { list in
                    PersonMemberRows(list: list, preview: preview)
                }
            case .albums, .role:
                PaginatedListContainer(key: kind) {
                    PaginatedList(
                        queries: library.personReads.albums(personId, kind),
                        onError: { [messages] in messages.show($0) }
                    )
                } content: { list in
                    PersonAlbumRows(list: list, showsArtists: kind != .albums, preview: preview)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The rows of a section's list that the page shows of the section `preview`,
/// or every row when `preview` is nil, one under another, each drawn by `row`
/// from the row read at its position, which is nil while the list has not read
/// it yet.
private struct PersonRowList<Row: Identifiable & Sendable & Equatable, RowView: View>: View
where Row.ID: Sendable {
    @CountsBody(PersonRowList.self)
    private var countsBody

    let list: PaginatedList<Row>
    let preview: BridgePersonSection?
    let row: (Row?) -> RowView

    init(
        list: PaginatedList<Row>,
        preview: BridgePersonSection?,
        @ViewBuilder row: @escaping (Row?) -> RowView
    ) {
        self.list = list
        self.preview = preview
        self.row = row
    }

    var body: some View {
        // The list's container lays its content over one another; a stack
        // sets the rows one under another.
        LazyVStack(alignment: .leading, spacing: 0) {
            KeptListRows(
                list: list,
                limit: preview.map { section in
                    { @MainActor in section.positionsLaidOut(of: list) }
                }
            ) { position in
                row(list.row(at: position))
            }
        }
        .keptList(list, section: preview?.kind)
        .countsLayout(countsBody)
    }
}

/// The people of a Members or Member of section, each a row with their
/// picture and name, and what they play when a catalog says, that opens their
/// page.
private struct PersonMemberRows: View {
    @CountsBody(PersonMemberRows.self)
    private var countsBody

    let list: PaginatedList<BridgePersonMember>
    let preview: BridgePersonSection?

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        // The list's container lays its content over one another; a stack
        // sets the notice under the rows.
        VStack(alignment: .leading, spacing: 0) {
            rows
            IosMembershipDiscogsNotice(list: list, onPersonPage: preview != nil)
        }
        .countsLayout(countsBody)
    }

    private var rows: some View {
        PersonRowList(list: list, preview: preview) { member in
            if let member {
                IosLibraryRow(
                    title: member.name,
                    subtitle: member.instruments.isEmpty
                        ? nil : ListFormatter.localizedString(byJoining: member.instruments),
                    art: .picture(member.picture.map(ImageContent.libraryImage))
                ) {
                    open(.artist(id: member.personId))
                }
            }
            else {
                IosLibraryRowPlaceholder()
            }
        }
    }
}

/// The notice about Discogs' data under the rows of a membership section, when
/// Discogs named a membership the view shows.
private struct IosMembershipDiscogsNotice: View {
    @CountsBody(IosMembershipDiscogsNotice.self)
    private var countsBody

    let list: PaginatedList<BridgePersonMember>
    let onPersonPage: Bool

    var body: some View {
        Group {
            if let page = list.discogsNoticePage(onPersonPage: onPersonPage) {
                IosDiscogsDataNotice(page: page)
            }
        }
        .countsLayout(countsBody)
    }
}

/// A section's albums, each a row that opens the album: the year, and for a
/// role's albums the artists that made them before it.
private struct PersonAlbumRows: View {
    @CountsBody(PersonAlbumRows.self)
    private var countsBody

    let list: PaginatedList<BridgeAlbumAppearance>
    let showsArtists: Bool
    let preview: BridgePersonSection?

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        PersonRowList(list: list, preview: preview) { row in
            if let row {
                IosLibraryRow(
                    title: row.album.title,
                    subtitle: subtitle(row.album),
                    art: .cover(row.album.cover.map(ImageContent.libraryImage))
                ) {
                    open(.album(id: row.album.id))
                }
            }
            else {
                IosLibraryRowPlaceholder()
            }
        }
        .countsLayout(countsBody)
    }

    private func subtitle(_ album: BridgeAlbum) -> String? {
        let year = album.year.map { PressingText.year($0) }
        guard showsArtists else { return year }
        return [album.artistLine.text, year].compactMap { $0 }.commaJoined
    }
}

/// The works section's rows, each work with its parts beneath it, as core
/// hands them.
private struct PersonWorkRows: View {
    @CountsBody(PersonWorkRows.self)
    private var countsBody

    let list: PaginatedList<BridgePersonWork>
    let preview: BridgePersonSection?

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        PersonRowList(list: list, preview: preview) { row in
            if let row {
                IosLibraryRow(
                    title: row.work.title,
                    subtitle: row.work.composerNames,
                    art: .cover(row.work.representativeCover.map(ImageContent.libraryImage)),
                    part: row.part
                ) {
                    open(.work(id: row.pageWorkId))
                }
            }
            else {
                IosLibraryRowPlaceholder()
            }
        }
        .countsLayout(countsBody)
    }
}
