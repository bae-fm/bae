import AppKit

/// Where a picture of a view draws something over its background, which is the
/// colour of the picture's top left pixel.
extension NSBitmapImageRep {
    /// Each run of rows of pixels that draw something, from the top: its first
    /// row, and the columns that its drawing spans.
    func inkedLines() -> [(top: Int, columns: ClosedRange<Int>)] {
        guard let background = colorAt(x: 0, y: 0) else { return [] }
        var lines: [(top: Int, columns: ClosedRange<Int>)] = []
        var previousInked = false
        for row in 0..<pixelsHigh {
            let inked = (0..<pixelsWide)
                .filter { column in
                    colorAt(x: column, y: row)
                        .map { $0.differs(from: background) } ?? false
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
}

extension NSColor {
    fileprivate func differs(from other: NSColor) -> Bool {
        guard let one = usingColorSpace(.sRGB),
            let two = other.usingColorSpace(.sRGB)
        else { return true }
        return abs(one.redComponent - two.redComponent) > 0.02
            || abs(one.greenComponent - two.greenComponent) > 0.02
            || abs(one.blueComponent - two.blueComponent) > 0.02
            || abs(one.alphaComponent - two.alphaComponent) > 0.02
    }
}
