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
    let layout: Layout

    enum Layout {
        case albums(columns: Int)
        case rows

        init?(kind: BridgePersonSectionKind, columns: @autoclosure () -> Int?) {
            if kind.isWorks || kind.isMembers {
                self = .rows
            }
            else if let columns = columns() {
                self = .albums(columns: columns)
            }
            else {
                return nil
            }
        }
    }

    var body: some View {
        Group {
            switch (list, layout) {
            case (.albums(let albums), .albums(let columns)):
                MacArtistAlbumGrid(
                    positions: { previewPositions ?? albums.positionCount },
                    columns: columns,
                    epoch: albums.loadEpoch,
                    entry: { albums.row(at: $0) },
                    hold: { await albums.holdPage(containing: $0) }
                )
            case (.members(let members), _):
                PositionRows(list: members, previewPositions: previewPositions)
                {
                    MacPersonMemberRow(row: $0)
                }
            case (.works(let works), _):
                PositionRows(list: works, previewPositions: previewPositions) {
                    MacPersonWorkRow(row: $0)
                }
            case (.albums, .rows):
                preconditionFailure("an album section requires a grid layout")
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
    let previewPositions: Int?
    @ViewBuilder
    let row: (Row) -> RowView

    var body: some View {
        let shown = previewPositions ?? list.positionCount
        LazyVStack(alignment: .leading, spacing: ThemeSpace.hairline) {
            ForEach(0..<shown, id: \.self) { index in
                ZStack {
                    if let entry = list.row(at: index) {
                        row(entry)
                    }
                    else {
                        Color.clear.frame(height: ThemeSize.rowArtwork)
                    }
                }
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
