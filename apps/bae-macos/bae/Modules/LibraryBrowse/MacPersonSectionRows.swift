import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacServices
import SwiftUI

/// The rows of a person's section. Each row on screen keeps the list loading
/// it, so a long list reads only the rows near the screen.
struct MacPersonSectionRows: View {
    @CountsBody(MacPersonSectionRows.self)
    private var countsBody

    let list: PersonSectionList
    /// The positions core assigns to the preview, or nil for the full section.
    let previewPositions: Int?
    /// How many tiles a row holds.
    let columns: Int

    var body: some View {
        let positions = previewPositions ?? list.positionCount
        Group {
            switch list {
            case .albums(let albums):
                MacArtistAlbumGrid(
                    positions: positions,
                    columns: columns,
                    epoch: albums.loadEpoch,
                    entry: { albums.row(at: $0) },
                    hold: { await albums.holdPage(containing: $0) }
                )
            case .members(let members):
                PositionRows(list: members, shown: positions) {
                    MacPersonMemberRow(row: $0)
                }
            case .works(let works):
                PositionRows(list: works, shown: positions) { row in
                    if let row {
                        MacPersonWorkRow(row: row)
                    }
                    else {
                        Color.clear.frame(height: ThemeSize.rowArtwork)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The first `shown` positions of a paginated list as rows, each row asking
/// the list to hold the page it is in.
private struct PositionRows<
    Row: Identifiable & Sendable & Equatable,
    RowView: View
>: View where Row.ID: Sendable {
    @CountsBody(PositionRows.self)
    private var countsBody

    let list: PaginatedList<Row>
    let shown: Int
    @ViewBuilder
    let row: (Row?) -> RowView

    var body: some View {
        LazyVStack(alignment: .leading, spacing: ThemeSpace.hairline) {
            ForEach(0..<shown, id: \.self) { index in
                row(list.row(at: index))
                    .readTaskOnAppearance(
                        id: RowLoadID(epoch: list.loadEpoch, index: index)
                    ) {
                        await list.holdPage(containing: index)
                    }
            }
        }
        .countsLayout(countsBody)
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

/// A member's row in a person's Members or Member of section: the picture,
/// the name and what the person plays there; it opens the person. A row core
/// has not delivered yet draws as a gap of a row's height.
struct MacPersonMemberRow: View {
    @CountsBody(MacPersonMemberRow.self)
    private var countsBody

    let row: BridgePersonMember?
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        Group {
            if let row {
                MacLibraryRowButton(
                    picture: row.picture,
                    title: row.name,
                    subtitle: ListFormatter.localizedString(
                        byJoining: row.instruments
                    ),
                    bleed: true,
                    action: { uiStore.openPerson(row.personId) }
                )
            }
            else {
                Color.clear.frame(height: ThemeSize.rowArtwork)
            }
        }
        .countsLayout(countsBody)
    }
}
