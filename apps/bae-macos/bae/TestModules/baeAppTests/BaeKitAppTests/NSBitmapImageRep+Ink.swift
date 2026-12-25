import AppKit
import Testing

/// Where a picture of a view draws something over its background, which is the
/// colour of the picture's top left pixel.
extension NSBitmapImageRep {
    /// Each run of rows of pixels that draw something, from the top: its first
    /// row, and the columns that its drawing spans.
    func inkedLines() throws -> [(top: Int, columns: ClosedRange<Int>)] {
        let background = try color(column: 0, row: 0)
        var lines: [(top: Int, columns: ClosedRange<Int>)] = []
        var previousInked = false
        for row in 0..<pixelsHigh {
            let inked = try (0..<pixelsWide)
                .filter { column in
                    try color(column: column, row: row)
                        .differs(from: background)
                }
            guard let first = inked.first, let last = inked.last else {
                previousInked = false
                continue
            }
            if previousInked, let line = lines.popLast() {
                lines.append(
                    (
                        line.top,
                        min(
                            line.columns.lowerBound,
                            first
                        )...max(line.columns.upperBound, last)
                    )
                )
            }
            else {
                lines.append((row, first...last))
            }
            previousInked = true
        }
        return lines
    }

    /// Each run of columns of pixels that draw something, from the left: its
    /// columns, and the rows that its drawing spans.
    func inkedColumns() throws
        -> [(columns: ClosedRange<Int>, rows: ClosedRange<Int>)]
    {
        let background = try color(column: 0, row: 0)
        var runs: [(columns: ClosedRange<Int>, rows: ClosedRange<Int>)] = []
        var previousInked = false
        for column in 0..<pixelsWide {
            let inked = try (0..<pixelsHigh)
                .filter { row in
                    try color(column: column, row: row)
                        .differs(from: background)
                }
            guard let first = inked.first, let last = inked.last else {
                previousInked = false
                continue
            }
            if previousInked, let run = runs.popLast() {
                runs.append(
                    (
                        run.columns.lowerBound...column,
                        min(
                            run.rows.lowerBound,
                            first
                        )...max(run.rows.upperBound, last)
                    )
                )
            }
            else {
                runs.append((column...column, first...last))
            }
            previousInked = true
        }
        return runs
    }

    private func color(column: Int, row: Int) throws -> NSColor {
        try #require(colorAt(x: column, y: row)?.usingColorSpace(.sRGB))
    }
}

extension NSColor {
    /// Whether two colours of the same colour space look different.
    fileprivate func differs(from other: NSColor) -> Bool {
        abs(redComponent - other.redComponent) > 0.02
            || abs(greenComponent - other.greenComponent) > 0.02
            || abs(blueComponent - other.blueComponent) > 0.02
            || abs(alphaComponent - other.alphaComponent) > 0.02
    }
}
