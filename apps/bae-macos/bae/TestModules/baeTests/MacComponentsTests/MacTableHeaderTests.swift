import AppKit
import Testing

@testable import MacComponents

/// The sort's chevron in a table's header points as AppKit's own sort
/// indicators do: up for an ascending sort, down for a descending one.
@MainActor
@Suite("A table header's sort chevron")
struct MacTableHeaderTests {
    @Test(
        "points up for ascending and down for descending",
        arguments: [
            true, false,
        ]
    )
    func pointsAsAppKitDoes(ascending: Bool) throws {
        let (top, bottom) = try chevronEnds(ascending: ascending)
        // A chevron's apex is narrow, and its two ends are far apart.
        if ascending {
            #expect(top < bottom)
        }
        else {
            #expect(top > bottom)
        }
    }

    /// How wide the chevron's ink is in its topmost row and in its bottommost
    /// row, in pixels, in a header with no title.
    private func chevronEnds(ascending: Bool) throws -> (Int, Int) {
        let table = NSTableView()
        let column = NSTableColumn(identifier: .init("name"))
        column.width = 100
        let cell = MacTableHeaderCell(textCell: "")
        cell.sortKey = "name"
        column.headerCell = cell
        table.addTableColumn(column)
        let header = MacTableHeader(
            frame: NSRect(x: 0, y: 0, width: 100, height: 28)
        )
        table.headerView = header
        table.showSortIndicator(key: "name", ascending: ascending)

        // The first column draws no divider, so the cell draws only the
        // chevron, flipped as the header view is.
        let drawn = NSImage(size: header.bounds.size, flipped: true) { frame in
            cell.draw(withFrame: frame, in: header)
            return true
        }
        let bitmap = try #require(
            drawn.tiffRepresentation.flatMap(NSBitmapImageRep.init(data:))
        )
        let rows: [Int] = (0..<bitmap.pixelsHigh)
            .compactMap { y in
                let inked = (0..<bitmap.pixelsWide)
                    .filter { x in
                        (bitmap.colorAt(x: x, y: y)?.alphaComponent ?? 0) > 0.5
                    }
                guard let first = inked.first, let last = inked.last else {
                    return nil
                }
                return last - first + 1
            }
        return (try #require(rows.first), try #require(rows.last))
    }
}
