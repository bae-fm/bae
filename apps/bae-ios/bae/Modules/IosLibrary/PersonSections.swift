import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The sections a person's page has, in the page's order, each a pinned
/// heading with the section's counts over its first rows: what it lists, the
/// albums and works the library lacks among them, and what the library holds.
/// A heading offers See all when core says so, which opens the section whole.
struct PersonSections: View {
    @CountsBody(PersonSections.self)
    private var countsBody

    let personId: String
    let sections: [BridgeListedSection]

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
                    inLibrary: Int(section.held),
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
/// parts beneath. Both list what the library holds, then what it lacks.
struct PersonSectionRows: View {
    @CountsBody(PersonSectionRows.self)
    private var countsBody

    let personId: String
    let kind: BridgePersonSectionKind
    let preview: BridgeListedSection?

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            switch kind.source {
            case .catalogued(.works):
                PaginatedListContainer(key: personId) {
                    PaginatedList(
                        queries: library.personReads.listedWorks(personId),
                        onError: { [messages] in messages.show($0) }
                    )
                } content: { list in
                    PersonWorkRows(list: list, preview: preview)
                }
            case .catalogued(let section):
                PaginatedListContainer(key: kind) {
                    PaginatedList(
                        queries: library.personReads.listedAlbums(personId, section),
                        onError: { [messages] in messages.show($0) }
                    )
                } content: { list in
                    PersonAlbumRows(list: list, preview: preview)
                }
            case .membership(let section):
                PaginatedListContainer(key: kind) {
                    PaginatedList(
                        queries: library.personReads.members(personId, section),
                        onError: { [messages] in messages.show($0) }
                    )
                } content: { list in
                    PersonMemberRows(list: list, preview: preview)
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
    let preview: BridgeListedSection?
    let row: (Row?) -> RowView

    init(
        list: PaginatedList<Row>,
        preview: BridgeListedSection?,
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
    let preview: BridgeListedSection?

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
                IosDiscogsDataNotice(page: page, underRows: true)
            }
        }
        .countsLayout(countsBody)
    }
}

/// A section's albums, each a row that opens its page: one the library holds,
/// with its year, after the artists that made it on a role's section; or one
/// the library lacks, dimmed. Discogs' data notice ends
/// the section when Discogs named an album that the library lacks in it.
private struct PersonAlbumRows: View {
    @CountsBody(PersonAlbumRows.self)
    private var countsBody

    let list: PaginatedList<BridgeListedAlbum>
    let preview: BridgeListedSection?

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        // The list's container lays its content over one another; a stack
        // sets the notice under the rows.
        VStack(alignment: .leading, spacing: 0) {
            PersonRowList(list: list, preview: preview) { row in
                if let row {
                    libraryRow(row)
                }
                else {
                    IosLibraryRowPlaceholder()
                }
            }
            // A preview whose rows show none of what Discogs named has no
            // notice.
            if preview == nil || preview?.discogsPage != nil {
                IosListedDiscogsNotice(list: list, preview: preview)
            }
        }
        .countsLayout(countsBody)
    }

    private func libraryRow(_ row: BridgeListedAlbum) -> IosLibraryRow {
        switch row {
        case .held(let entry):
            IosLibraryRow(
                title: entry.album.title,
                subtitle: entry.detailLine(),
                art: .cover(entry.album.cover.map(ImageContent.libraryImage))
            ) {
                open(.album(id: entry.album.id))
            }
        case .lacked(let item):
            IosLibraryRow(
                title: item.title,
                subtitle: item.detailLine(),
                art: .cover(item.coverUrl.map(ImageContent.catalogCover)),
                notInLibrary: true
            ) {
                open(.lackedAlbum(itemId: item.id))
            }
        }
    }
}

/// The notice about Discogs' data under a section's albums, when Discogs named
/// one the library lacks among the ones the view shows.
private struct IosListedDiscogsNotice: View {
    @CountsBody(IosListedDiscogsNotice.self)
    private var countsBody

    let list: PaginatedList<BridgeListedAlbum>
    /// The section whose preview the albums are, or nil for the whole list.
    let preview: BridgeListedSection?

    var body: some View {
        Group {
            if let page = list.discogsNoticePage(under: preview) {
                IosDiscogsDataNotice(page: page, underRows: true)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The works section's rows: each work the library's credits list, with its
/// parts beneath it, then the works the catalogs list: the ones the library
/// holds and the ones it lacks, dimmed, each opening its page.
private struct PersonWorkRows: View {
    @CountsBody(PersonWorkRows.self)
    private var countsBody

    let list: PaginatedList<BridgeListedWork>
    let preview: BridgeListedSection?

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        PersonRowList(list: list, preview: preview) { row in
            if let row {
                libraryRow(row)
            }
            else {
                IosLibraryRowPlaceholder()
            }
        }
        .countsLayout(countsBody)
    }

    private func libraryRow(_ item: BridgeListedWork) -> IosLibraryRow {
        switch item {
        case .credited(let row):
            IosLibraryRow(
                title: row.work.title,
                subtitle: row.work.composerNames,
                art: .cover(row.work.representativeCover.map(ImageContent.libraryImage)),
                part: row.part
            ) {
                open(.work(id: row.pageWorkId))
            }
        case .catalogued(let work):
            IosLibraryRow(
                title: work.title,
                subtitle: work.composerNames,
                art: .cover(work.representativeCover.map(ImageContent.libraryImage))
            ) {
                open(.work(id: work.workId))
            }
        case .lacked(let lacked):
            IosLibraryRow(
                title: lacked.title,
                subtitle: lacked.credit,
                art: .cover(nil),
                notInLibrary: true
            ) {
                open(.lackedWork(workKey: lacked.id))
            }
        }
    }
}
