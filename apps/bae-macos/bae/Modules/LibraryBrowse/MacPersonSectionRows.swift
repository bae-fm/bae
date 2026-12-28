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
    /// The section whose preview the rows are, or nil for the full section.
    let preview: BridgeListedSection?
    /// How many tiles a row of albums holds, or nil until the section has a
    /// width.
    let columns: Int?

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
                                columns: columns
                            )
                        }
                    }
                    .keptList(albums, section: preview?.kind)
                    // A preview whose tiles show none of what Discogs
                    // named has no notice.
                    if preview == nil || preview?.discogsPage != nil {
                        MacListedDiscogsNotice(
                            list: albums,
                            preview: preview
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
                PositionRows(list: works, preview: preview) {
                    MacPersonListedWorkRow(item: $0)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The notice about Discogs' data under a section's albums, when Discogs named
/// one the library lacks among the ones the view shows. It arrives with the
/// rows: on the person's page the section says where it leads, and over the
/// whole list the list's own window does.
private struct MacListedDiscogsNotice: View {
    @CountsBody(MacListedDiscogsNotice.self)
    private var countsBody

    let list: PaginatedList<BridgeListedAlbum>
    /// The section whose preview the albums are, or nil for the whole list.
    let preview: BridgeListedSection?

    var body: some View {
        Group {
            if list.delivered != nil, let page {
                MacDiscogsDataNotice(page: page)
                    // The person's page stacks a section's parts with no
                    // space of their own; the whole list's stack spaces them.
                    .padding(.top, preview == nil ? 0 : ThemeSpace.group)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .countsLayout(countsBody)
    }

    private var page: URL? {
        if let preview {
            preview.discogsPage
        }
        else {
            list.wholeListDiscogsPage
        }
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

    let item: BridgeListedWork
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        Group {
            switch item {
            case .credited(let row):
                MacPersonWorkRow(row: row)
            case .catalogued(let work):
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
                    action: { uiStore.openLackedWork(lacked.id) }
                )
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
