import BaeKit
import BaeKitViews
import SwiftUI

/// Views that share a line of the table.
private struct PressingTableLine {
    enum Kind {
        case columnNames, card, row, full
    }

    struct View {
        let piece: PressingPiece?
        let subview: LayoutSubview
    }

    let kind: Kind
    var views: [View] = []
}

/// The width of each column in a table of one width, and where each starts.
private struct PressingColumnWidths {
    struct Extent {
        let start: CGFloat
        let width: CGFloat
    }

    var table: CGFloat
    var details: CGFloat
    /// Each column of the table: the columns before the details and one for
    /// each kind.
    var extents: [PressingColumn: Extent] = [:]
    var detailsStart: CGFloat = 0
    var chevronEnd: CGFloat = 0

    /// The place of `column`, which the table must have.
    func extent(of column: PressingColumn) -> Extent {
        guard let extent = extents[column] else {
            preconditionFailure("the pressing table has no column \(column)")
        }
        return extent
    }
}

/// Where one view of the table goes.
private struct PressingPlacement {
    let subview: LayoutSubview
    var origin: CGPoint
    let proposal: ProposedViewSize
    var anchor = UnitPoint.topLeading
}

/// Places the pressing table's views. Each column takes the ideal width of its
/// widest cell, which the layout asks the cells for as it places them, so one
/// pass lays the table out. The table takes the width it is offered: columns
/// past its right edge go on past it, where the pane's scroll cuts them.
struct PressingTableLayout: Layout {
    /// The width the label column takes where the table has room.
    private static let labelRoomyWidth: CGFloat = 200
    /// The least width of the details column.
    private static let detailsLeastWidth: CGFloat = 100
    /// The chevron's column: its 11 point frame and a section's space before
    /// it, less the row's 8 point inset that the board's column holds.
    private var chevronColumnWidth: CGFloat {
        11 + ThemeSpace.section - MacPressingRow.horizontalPadding
    }

    let kinds: [PressingKind]

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        let (size, _) = arrange(width: proposal.width, subviews: subviews)
        return size
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        let (_, placements) = arrange(width: bounds.width, subviews: subviews)
        for placement in placements {
            placement.subview.place(
                at: CGPoint(
                    x: bounds.minX + placement.origin.x,
                    y: bounds.minY + placement.origin.y
                ),
                anchor: placement.anchor,
                proposal: placement.proposal
            )
        }
    }

    private func lines(_ subviews: Subviews) -> [PressingTableLine] {
        var lines: [PressingTableLine] = []
        for view in subviews {
            let piece = view[LayoutPieceKey.self] as? PressingPiece
            switch piece {
            case nil: lines.append(PressingTableLine(kind: .full))
            case .cover?: lines.append(PressingTableLine(kind: .card))
            case .rowBackground?: lines.append(PressingTableLine(kind: .row))
            case .columnName?:
                if lines.last?.kind != .columnNames {
                    lines.append(PressingTableLine(kind: .columnNames))
                }
            case .cardTitles?, .cardRule?, .rowControl?, .cell?, .details?,
                .chevron?, .rowFooter?:
                break
            }
            precondition(
                !lines.isEmpty,
                "the pressing table's first view starts no line"
            )
            lines[lines.count - 1].views
                .append(
                    PressingTableLine.View(piece: piece, subview: view)
                )
        }
        return lines
    }

    private func columns(width offered: CGFloat?, lines: [PressingTableLine])
        -> PressingColumnWidths
    {
        var widths: [PressingColumn: CGFloat] = [:]
        let all = PressingColumn.beforeDetails + kinds.map { .kind($0) }
        for column in all {
            widths[column] = column.leastWidth
        }
        for line in lines {
            for entry in line.views {
                switch entry.piece {
                case .cell(let column)?, .columnName(let column)?:
                    widths[column] = max(
                        widths[column, default: 0],
                        entry.subview.sizeThatFits(.unspecified).width
                    )
                default: break
                }
            }
        }
        // The columns before the details, the details, the kinds and the
        // chevron stand an edge apart.
        let gaps = CGFloat(all.count + 1) * ThemeSpace.edge
        let label = widths[.label, default: 0]
        let fixed =
            widths.values.reduce(0, +) - label + chevronColumnWidth + gaps
            + 2 * MacPressingRow.horizontalPadding
        let width: CGFloat
        if let offered, offered.isFinite {
            width = offered
        }
        else {
            width = fixed + label + Self.detailsLeastWidth
        }
        // The label column takes its room before the details do.
        let labelWidth = min(
            max(label, Self.labelRoomyWidth),
            max(label, width - fixed - Self.detailsLeastWidth)
        )
        widths[.label] = labelWidth
        var result = PressingColumnWidths(
            table: width,
            details: max(Self.detailsLeastWidth, width - fixed - labelWidth)
        )
        place(&result, widths: widths)
        return result
    }

    /// Sets where each column starts, from the width of each, which has every
    /// column of the table.
    private func place(
        _ result: inout PressingColumnWidths,
        widths: [PressingColumn: CGFloat]
    ) {
        func columnWidth(of column: PressingColumn) -> CGFloat {
            guard let width = widths[column] else {
                preconditionFailure(
                    "the pressing table has no column \(column)"
                )
            }
            return width
        }
        var x = MacPressingRow.horizontalPadding
        for column in PressingColumn.beforeDetails {
            let placed = columnWidth(of: column)
            result.extents[column] = .init(start: x, width: placed)
            x += placed + ThemeSpace.edge
        }
        result.detailsStart = x
        x += result.details + ThemeSpace.edge
        for kind in kinds {
            let placed = columnWidth(of: .kind(kind))
            result.extents[.kind(kind)] = .init(start: x, width: placed)
            x += placed + ThemeSpace.edge
        }
        result.chevronEnd = x + chevronColumnWidth
    }

    private func arrange(
        width: CGFloat?,
        subviews: Subviews
    ) -> (CGSize, [PressingPlacement]) {
        let lines = lines(subviews)
        let columns = columns(width: width, lines: lines)
        var placements: [PressingPlacement] = []
        var y: CGFloat = 0
        var previous: PressingTableLine.Kind?
        for line in lines {
            if let previous {
                // A card starts its album, a section's space from the album
                // before it.
                y +=
                    line.kind == .card && previous != .columnNames
                    ? ThemeSpace.section : ThemeSpace.line
            }
            previous = line.kind
            switch line.kind {
            case .full:
                for view in line.views.map(\.subview) {
                    let proposal = ProposedViewSize(
                        width: columns.table,
                        height: nil
                    )
                    placements.append(
                        PressingPlacement(
                            subview: view,
                            origin: CGPoint(x: 0, y: y),
                            proposal: proposal
                        )
                    )
                    y += view.sizeThatFits(proposal).height
                }
            case .columnNames:
                y += placeCells(line, columns, y: y, into: &placements)
            case .card:
                y += placeCard(line, columns, y: y, into: &placements)
            case .row:
                y += placeRow(line, columns, y: y, into: &placements)
            }
        }
        return (CGSize(width: columns.table, height: y), placements)
    }

    /// Places a line's cells, centred on one another, and gives the line's
    /// height.
    private func placeCells(
        _ line: PressingTableLine,
        _ columns: PressingColumnWidths,
        y: CGFloat,
        into placements: inout [PressingPlacement]
    ) -> CGFloat {
        var cells: [PressingPlacement] = []
        var height: CGFloat = 0
        for entry in line.views {
            let start: CGFloat
            let width: CGFloat
            var anchor = UnitPoint.leading
            switch entry.piece {
            case .cell(let column)?, .columnName(let column)?:
                let extent = columns.extent(of: column)
                start = extent.start
                width = extent.width
                if case .kind = column {
                    anchor = .center
                }
            case .details?:
                start = columns.detailsStart
                width = columns.details
            case .chevron?:
                start = columns.chevronEnd
                width = chevronColumnWidth
                anchor = .trailing
            default: continue
            }
            let proposal = ProposedViewSize(width: width, height: nil)
            height = max(height, entry.subview.sizeThatFits(proposal).height)
            cells.append(
                PressingPlacement(
                    subview: entry.subview,
                    origin: CGPoint(
                        x: anchor == .center ? start + width / 2 : start,
                        y: y
                    ),
                    proposal: proposal,
                    anchor: anchor
                )
            )
        }
        for var cell in cells {
            cell.origin.y += height / 2
            placements.append(cell)
        }
        return height
    }
}

// MARK: - Cards and rows

extension PressingTableLayout {
    /// Places a release card: the cover in the year's column, the titles from
    /// the label column on, and the rule under both.
    private func placeCard(
        _ line: PressingTableLine,
        _ columns: PressingColumnWidths,
        y: CGFloat,
        into placements: inout [PressingPlacement]
    ) -> CGFloat {
        let inset = MacPressingRow.horizontalPadding
        let titlesStart = columns.extent(of: .label).start
        let titlesProposal = ProposedViewSize(
            width: max(
                0,
                columns.table - titlesStart - ThemeSpace.edge - inset
            ),
            height: nil
        )
        let bandHeight = cardBandHeight(line, titles: titlesProposal)
        var height = bandHeight
        for entry in line.views {
            switch entry.piece {
            case .cover?:
                placements.append(
                    PressingPlacement(
                        subview: entry.subview,
                        origin: CGPoint(x: inset, y: y + bandHeight / 2),
                        proposal: .unspecified,
                        anchor: .leading
                    )
                )
            case .cardTitles?:
                placements.append(
                    PressingPlacement(
                        subview: entry.subview,
                        origin: CGPoint(x: titlesStart, y: y + bandHeight / 2),
                        proposal: titlesProposal,
                        anchor: .leading
                    )
                )
            case .cardRule?:
                let proposal = ProposedViewSize(
                    width: columns.table,
                    height: nil
                )
                placements.append(
                    PressingPlacement(
                        subview: entry.subview,
                        origin: CGPoint(
                            x: 0,
                            y: y + bandHeight + ThemeSpace.related
                        ),
                        proposal: proposal
                    )
                )
                height +=
                    ThemeSpace.related
                    + entry.subview.sizeThatFits(proposal).height
            default: break
            }
        }
        return height
    }

    /// The height of a card's cover and titles side by side.
    private func cardBandHeight(
        _ line: PressingTableLine,
        titles: ProposedViewSize
    ) -> CGFloat {
        line.views.reduce(0) { height, entry in
            switch entry.piece {
            case .cover?:
                max(height, entry.subview.sizeThatFits(.unspecified).height)
            case .cardTitles?:
                max(height, entry.subview.sizeThatFits(titles).height)
            default: height
            }
        }
    }

    /// Places a pressing's row: its cells inside the row's inset, its control
    /// under them, its footer below, and its background behind all of it.
    private func placeRow(
        _ line: PressingTableLine,
        _ columns: PressingColumnWidths,
        y: CGFloat,
        into placements: inout [PressingPlacement]
    ) -> CGFloat {
        let cellsTop = y + ThemeSpace.compact
        let cellsHeight = placeCells(
            line,
            columns,
            y: cellsTop,
            into: &placements
        )
        var height = cellsHeight + 2 * ThemeSpace.compact
        for entry in line.views {
            guard case .rowFooter? = entry.piece else { continue }
            let proposal = ProposedViewSize(width: columns.table, height: nil)
            placements.append(
                PressingPlacement(
                    subview: entry.subview,
                    origin: CGPoint(x: 0, y: y + height),
                    proposal: proposal
                )
            )
            height += entry.subview.sizeThatFits(proposal).height
        }
        for entry in line.views {
            switch entry.piece {
            case .rowBackground?:
                placements.append(
                    PressingPlacement(
                        subview: entry.subview,
                        origin: CGPoint(x: 0, y: y),
                        proposal: ProposedViewSize(
                            width: columns.table,
                            height: height
                        )
                    )
                )
            case .rowControl?:
                placements.append(
                    PressingPlacement(
                        subview: entry.subview,
                        origin: CGPoint(
                            x: MacPressingRow.horizontalPadding,
                            y: cellsTop
                        ),
                        proposal: ProposedViewSize(
                            width: columns.table - 2
                                * MacPressingRow.horizontalPadding,
                            height: cellsHeight
                        )
                    )
                )
            default: break
            }
        }
        return height
    }
}
