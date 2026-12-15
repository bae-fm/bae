import AppKit
import BaeKit
import SwiftUI

/// A column header of a table as the boards draw it: the title in the detail
/// text and secondary colour, the sort's chevron after it, a hairline between
/// columns, and no fill of AppKit's own. A column at the right packs the title
/// and the chevron against its right edge.
public final class MacTableHeaderCell: NSTableHeaderCell {
    /// The header's text is this far in from its column's edge, or from the
    /// hairline at that edge.
    private static let padding = ThemeSpace.compact
    /// The chevron is this far after the title.
    private static let chevronGap = ThemeSpace.inline

    /// The sort descriptor key of this header's column, which the table's
    /// sort names when it sorts by the column.
    public var sortKey: String?

    private var titleFont: NSFont { ThemeText.detail.nsFont }

    public override init(textCell: String) {
        super.init(textCell: textCell)
        font = ThemeText.detail.nsFont
        textColor = NSColor(Theme.textSecondary)
        lineBreakMode = .byTruncatingTail
        usesSingleLineMode = true
    }

    @available(*, unavailable)
    public required init(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    /// Whether the table sorts by this column, and if so whether upward.
    private func sortedAscending(in controlView: NSView) -> Bool? {
        guard let table = (controlView as? NSTableHeaderView)?.tableView,
            let sort = table.sortDescriptors.first,
            sort.key == sortKey
        else {
            return nil
        }
        return sort.ascending
    }

    public override func draw(
        withFrame cellFrame: NSRect,
        in controlView: NSView
    ) {
        // The first column has no column before it to be separated from.
        let divider = cellFrame.minX > 1 ? ThemeSpace.hairline : 0
        NSColor(Theme.hairline).setFill()
        NSRect(
            x: cellFrame.minX,
            y: cellFrame.minY,
            width: divider,
            height: cellFrame.height
        )
        .fill()
        let title = NSAttributedString(
            string: stringValue,
            attributes: [
                .font: titleFont,
                .foregroundColor: NSColor(Theme.textSecondary),
            ]
        )
        let size = title.size()
        let chevron = sortedAscending(in: controlView)
            .map(Self.chevron(ascending:))
        let chevronRoom =
            chevron.map { Self.chevronGap + $0.size.width } ?? 0
        let content = size.width + chevronRoom
        let start =
            alignment == .right
            ? cellFrame.maxX - Self.padding - content
            : cellFrame.minX + divider + Self.padding
        title.draw(
            in: NSRect(
                x: start,
                y: cellFrame.midY - size.height / 2,
                width: min(
                    size.width,
                    cellFrame.width - divider - 2 * Self.padding - chevronRoom
                ),
                height: size.height
            )
        )
        if let chevron {
            chevron.draw(
                in: NSRect(
                    x: start + size.width + Self.chevronGap,
                    y: cellFrame.midY - chevron.size.height / 2,
                    width: chevron.size.width,
                    height: chevron.size.height
                )
            )
        }
    }

    /// The sort's chevron at its own size, pointing as AppKit's own sort
    /// indicators do: up for an ascending sort, down for a descending one.
    private static func chevron(ascending: Bool) -> NSImage {
        let name = ascending ? "chevron.up" : "chevron.down"
        guard
            let symbol = NSImage(
                systemSymbolName: name,
                accessibilityDescription: nil
            )?
            .withSymbolConfiguration(
                NSImage.SymbolConfiguration(
                    pointSize: ThemeIcon.badge.size,
                    weight: .bold
                )
            )
        else {
            preconditionFailure("the system has the \(name) symbol")
        }
        return symbol.tinted(NSColor(Theme.textSecondary))
    }
}

extension NSImage {
    /// The image's shape filled in `color`.
    fileprivate func tinted(_ color: NSColor) -> NSImage {
        NSImage(size: size, flipped: false) { rect in
            self.draw(in: rect)
            color.set()
            rect.fill(using: .sourceAtop)
            return true
        }
    }
}

/// A table's header as the boards draw it: the columns' own headers, each a
/// `MacTableHeaderCell`, over the table's surface, with a hairline under them,
/// and none of AppKit's header fill.
open class MacTableHeader: NSTableHeaderView {
    open override func draw(_ dirtyRect: NSRect) {
        guard let table = tableView else { return }
        for (index, column) in table.tableColumns.enumerated()
        where !column.isHidden {
            column.headerCell.draw(
                withFrame: headerRect(ofColumn: index),
                in: self
            )
        }
        NSColor(Theme.hairline).setFill()
        NSRect(
            x: bounds.minX,
            y: bounds.maxY - ThemeSpace.hairline,
            width: bounds.width,
            height: ThemeSpace.hairline
        )
        .fill()
    }
}
