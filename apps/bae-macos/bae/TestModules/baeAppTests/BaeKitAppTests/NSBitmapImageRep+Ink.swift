import AppKit
import Testing

/// Where a picture of a view draws something over its background, which is the
/// colour of the picture's top left pixel.
extension NSBitmapImageRep {
    /// Each run of rows of pixels that draw something, from the top: its first
    /// row, and the columns that its drawing spans.
    func inkedLines() throws -> [(top: Int, columns: ClosedRange<Int>)] {
        try inkedRuns(count: pixelsHigh, length: pixelsWide) { row, column in
            try color(column: column, row: row)
        }
        .map { ($0.lines.lowerBound, $0.span) }
    }

    /// Each run of columns of pixels that draw something, from the left: its
    /// columns, and the rows that its drawing spans.
    func inkedColumns() throws
        -> [(columns: ClosedRange<Int>, rows: ClosedRange<Int>)]
    {
        try inkedRuns(count: pixelsWide, length: pixelsHigh) { column, row in
            try color(column: column, row: row)
        }
        .map { ($0.lines, $0.span) }
    }

    /// Each run of neighbouring lines of pixels that draw something, out of
    /// `count` lines of `length` pixels: the run's lines, and the places along
    /// them that its drawing spans. `pixel` reads the pixel at a place of a
    /// line.
    private func inkedRuns(
        count: Int,
        length: Int,
        pixel: (_ line: Int, _ place: Int) throws -> NSColor
    ) throws -> [(lines: ClosedRange<Int>, span: ClosedRange<Int>)] {
        let background = try color(column: 0, row: 0)
        var runs: [(lines: ClosedRange<Int>, span: ClosedRange<Int>)] = []
        var previousInked = false
        for line in 0..<count {
            let inked = try (0..<length)
                .filter { try pixel(line, $0).differs(from: background) }
            guard let first = inked.first, let last = inked.last else {
                previousInked = false
                continue
            }
            if previousInked, let run = runs.popLast() {
                runs.append(
                    (
                        run.lines.lowerBound...line,
                        min(
                            run.span.lowerBound,
                            first
                        )...max(run.span.upperBound, last)
                    )
                )
            }
            else {
                runs.append((line...line, first...last))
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
