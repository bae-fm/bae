import BaeKit
import BaeKitViews
import SearchSignals
import SwiftUI

/// An identifier kind the band found, which heads a column of the pressing
/// table; a dot in the column marks each pressing the kind names.
enum PressingKind: Hashable, CaseIterable {
    case discId
    case barcode
    case catalog

    /// The kind's name, as the band's chip and the column's heading say it.
    var title: String {
        switch self {
        case .discId:
            SignalBadgeStyle.label(for: SignalBadgeStyle.Signal.discId)
        case .barcode:
            SignalBadgeStyle.label(for: SignalBadgeStyle.Signal.barcode)
        case .catalog: String(localized: "Catalog #")
        }
    }

    /// Whether the run's own text agrees with the pressing through this
    /// kind.
    func names(_ agreements: BridgeAgreements) -> Bool {
        switch self {
        case .discId: agreements.discId
        case .barcode: agreements.barcode
        case .catalog: agreements.catalog
        }
    }
}

extension PressingKind {
    /// The kind core says found releases.
    init(_ kind: BridgeIdentifierKind) {
        switch kind {
        case .discId: self = .discId
        case .barcode: self = .barcode
        case .catalog: self = .catalog
        }
    }
}

/// The width of the dot that marks a pressing a kind names.
let pressingDotSize: CGFloat = 6

/// A column of the table that takes the width of its widest cell.
enum PressingColumn: Hashable, Sendable {
    case year
    case label
    case catalog
    case country
    case format
    case kind(PressingKind)

    /// The columns before the details, which take the spare width.
    static let beforeDetails: [PressingColumn] = [
        .year, .label, .catalog, .country, .format,
    ]

    /// The least width the column takes, as wide as its widest cell
    /// otherwise.
    var leastWidth: CGFloat {
        switch self {
        // The board's 48 point column holds the row's 8 point inset.
        case .year: 40
        case .label: 0
        case .kind: pressingDotSize
        case .catalog, .country, .format: 0
        }
    }
}

/// The part a view plays in the table's layout. A view that says none is a
/// line of its own across the table.
enum PressingPiece: Sendable {
    /// A column's name over the first album.
    case columnName(PressingColumn)
    /// A release card's cover, which starts the card and its album.
    case cover
    /// A release card's title and artist, from the label column on.
    case cardTitles
    /// The rule under a release card.
    case cardRule
    /// The box behind a pressing's row, which starts the row.
    case rowBackground
    /// The control that picks a pressing, under its row's cells.
    case rowControl
    case cell(PressingColumn)
    case details
    case chevron
    /// What a pressing's row says under its cells.
    case rowFooter
}

extension EnvironmentValues {
    /// The identifier kinds the table has columns for.
    @Entry
    var pressingKinds: [PressingKind] = []
}

/// The pressings of Find online's results as one table: every row of every
/// album shares one grid, so each column starts at one x on every row. The
/// identifier kinds' names head their columns once, above the first album.
struct MacPressingTable<Content: View>: View {
    @CountsBody(MacPressingTable.self)
    private var countsBody

    let kinds: [PressingKind]
    /// The release groups, each a `MacReleaseGroup` whose views the layout
    /// places itself, so nothing may stack them in between.
    @ViewBuilder
    let content: Content

    var body: some View {
        PressingTableLayout(kinds: kinds) {
            ForEach(kinds, id: \.self) { kind in
                PressingCell(piece: .columnName(.kind(kind))) {
                    Text(kind.title)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textTertiary)
                }
            }
            content
        }
        .environment(\.pressingKinds, kinds)
        .countsLayout(countsBody)
    }
}

/// The cells of one pressing's row: the columns before the details, the
/// details, one column for each identifier kind, and the chevron. `cell` draws
/// the column it is asked for.
struct PressingTableRow<Cell: View, Details: View, Chevron: View>: View {
    @CountsBody(PressingTableRow.self)
    private var countsBody

    @Environment(\.pressingKinds)
    private var kinds

    /// What each cell's accessibility action does: picks the row.
    let pick: () -> Void
    @ViewBuilder
    let cell: (PressingColumn) -> Cell
    @ViewBuilder
    let details: Details
    @ViewBuilder
    let chevron: Chevron

    var body: some View {
        Group {
            ForEach(PressingColumn.beforeDetails, id: \.self) { column in
                PressingCell(piece: .cell(column), pick: pick) { cell(column) }
            }
            details
                .modifier(PicksRow(pick: pick))
                .layoutPiece(PressingPiece.details)
            ForEach(kinds, id: \.self) { kind in
                PressingCell(piece: .cell(.kind(kind)), pick: pick) {
                    cell(.kind(kind))
                }
            }
            chevron
                .layoutPiece(PressingPiece.chevron)
        }
        .countsLayout(countsBody)
    }
}

/// One cell of a column, cut at the column's edge.
struct PressingCell<Content: View>: View {
    @CountsBody(PressingCell.self)
    private var countsBody

    let piece: PressingPiece
    /// What the cell's accessibility action does; none for a column's name.
    var pick: (() -> Void)?
    @ViewBuilder
    let content: Content

    var body: some View {
        content
            .cutLine(.prose)
            .modifier(PicksRow(pick: pick))
            .layoutPiece(piece)
            .countsLayout(countsBody)
    }
}

/// Gives a cell the accessibility action that picks its row, where it has one.
/// The cell still reads as what it shows, a text or a dot, and not as a
/// button: the row is the one thing a person picks, and its cells are its
/// facts.
private struct PicksRow: ViewModifier {
    let pick: (() -> Void)?

    @ViewBuilder
    func body(content: Content) -> some View {
        if let pick {
            content
                .accessibilityAction { pick() }
                .accessibilityRemoveTraits(.isButton)
        }
        else {
            content
        }
    }
}
