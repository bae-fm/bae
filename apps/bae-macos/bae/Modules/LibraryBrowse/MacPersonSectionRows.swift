import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The rows of a person's section. Each row on screen keeps the list loading
/// it, so a long list reads only the rows near the screen.
struct MacPersonSectionRows: View {
    @CountsBody(MacPersonSectionRows.self)
    private var countsBody

    let list: PersonSectionList
    /// The section whose rows these are.
    let kind: BridgePersonSectionKind
    /// The section whose preview the rows are, or nil for the full section.
    let preview: BridgeListedSection?
    /// How many tiles a row of albums holds, or nil until the section has a
    /// width.
    let columns: Int?
    /// Where the whole list's Discogs data notice opens, for a See all view.
    var seeAllDiscogsPage: URL?

    var body: some View {
        Group {
            switch list {
            case .albums(let albums):
                if let columns {
                    MacArtistAlbumGrid(columns: columns) {
                        KeptListRows(
                            list: albums,
                            limit: preview.map { section in
                                { @MainActor in
                                    section.positionsLaidOut(of: albums)
                                }
                            }
                        ) { index in
                            MacArtistAlbumSlot(
                                item: albums.row(at: index),
                                credited: kind.isRole,
                                columns: columns
                            )
                        }
                    }
                    .keptList(albums, section: preview?.kind)
                    if let discogsPage {
                        MacListedDiscogsNotice(
                            list: albums,
                            page: discogsPage
                        )
                    }
                }
            case .members(let members):
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    PositionRows(list: members, preview: preview) {
                        MacPersonMemberRow(row: $0)
                    }
                    MacMembershipDiscogsNotice(
                        list: members,
                        onPersonPage: preview != nil
                    )
                }
            case .works(let works):
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    PositionRows(list: works, preview: preview) {
                        MacPersonListedWorkRow(item: $0)
                    }
                    if let discogsPage {
                        MacListedDiscogsNotice(list: works, page: discogsPage)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// Where the Discogs data notice of the albums or works the view shows
    /// opens: none where Discogs named none that the library lacks. A See all
    /// view passes its own.
    private var discogsPage: URL? {
        preview.map(\.discogsPages.personPage) ?? seeAllDiscogsPage
    }
}

/// The notice about Discogs' data under a section's albums or works, when
/// Discogs named one the library lacks among them. It arrives with the rows.
private struct MacListedDiscogsNotice: View {
    @CountsBody(MacListedDiscogsNotice.self)
    private var countsBody

    let list: PaginatedList<BridgeListedItem>
    let page: URL

    var body: some View {
        Group {
            if list.delivered != nil {
                MacDiscogsDataNotice(page: page)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The notice about Discogs' data under the rows of a membership section,
/// when Discogs named a membership the view shows.
private struct MacMembershipDiscogsNotice: View {
    @CountsBody(MacMembershipDiscogsNotice.self)
    private var countsBody

    let list: PaginatedList<BridgePersonMember>
    let onPersonPage: Bool

    var body: some View {
        Group {
            if let page = list.discogsNoticePage(onPersonPage: onPersonPage) {
                MacDiscogsDataNotice(page: page)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The positions of a paginated list as rows, each row asking the list to
/// hold the page it is in.
private struct PositionRows<
    Row: Identifiable & Sendable & Equatable,
    RowView: View
>: View where Row.ID: Sendable {
    @CountsBody(PositionRows.self)
    private var countsBody

    let list: PaginatedList<Row>
    let preview: BridgeListedSection?
    @ViewBuilder
    let row: (Row) -> RowView

    var body: some View {
        Group {
            // A preview is a few rows, which a stack that lays them all out
            // gives their heights, so the sections under it stand where they
            // are. A whole list is lazy.
            if preview == nil {
                LazyVStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                    rows
                }
            }
            else {
                VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                    rows
                }
            }
        }
        .keptList(list, section: preview?.kind)
        .countsLayout(countsBody)
    }

    private var rows: some View {
        KeptListRows(
            list: list,
            limit: preview.map { section in
                { @MainActor in section.positionsLaidOut(of: list) }
            }
        ) { index in
            ZStack {
                if let entry = list.row(at: index) {
                    row(entry)
                }
                else {
                    Color.clear.frame(height: MacLibraryRow.coveredHeight)
                }
            }
        }
    }
}

/// A work's row in a person's Works section. It opens the work.
struct MacPersonWorkRow: View {
    @CountsBody(MacPersonWorkRow.self)
    private var countsBody

    let row: BridgePersonWork
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        MacLibraryRowButton(
            picture: row.work.representativeCover,
            title: row.work.title,
            subtitle: row.work.composerNames,
            bleed: true,
            part: row.part,
            action: { uiStore.openWork(row.pageWorkId) }
        )
        .countsLayout(countsBody)
    }
}

/// A row of a person's Works section: a work the library's credits list, one
/// the library holds that a catalog lists for the person, or one the library
/// lacks, dimmed.
struct MacPersonListedWorkRow: View {
    @CountsBody(MacPersonListedWorkRow.self)
    private var countsBody

    let item: BridgeListedItem
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        Group {
            switch item {
            case .work(let row):
                MacPersonWorkRow(row: row)
            case .cataloguedWork(let work):
                MacLibraryRowButton(
                    picture: work.representativeCover,
                    title: work.title,
                    subtitle: work.composerNames,
                    bleed: true,
                    action: { uiStore.openWork(work.workId) }
                )
            case .lacked(let lacked):
                MacLibraryRowButton(
                    title: lacked.title,
                    subtitle: lacked.credit,
                    bleed: true,
                    notInLibrary: true,
                    action: {}
                )
            case .album:
                EmptyView()
            }
        }
        .countsLayout(countsBody)
    }
}

/// A member's row in a person's Members or Member of section: the picture,
/// the name and what the person plays there. It opens the person.
struct MacPersonMemberRow: View {
    @CountsBody(MacPersonMemberRow.self)
    private var countsBody

    let row: BridgePersonMember
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        MacLibraryRowButton(
            picture: row.picture,
            title: row.name,
            subtitle: ListFormatter.localizedString(
                byJoining: row.instruments
            ),
            bleed: true,
            action: { uiStore.openPerson(row.personId) }
        )
        .countsLayout(countsBody)
    }
}
