import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeTestSupport

/// The line under a step's headline, in windows of two widths.
@MainActor
@Suite("Step")
struct MacStepTests {
    @Test("the line under a step's headline leaves no word alone")
    func theLineUnderAStepsHeadlineLeavesNoWordAlone() async throws {
        // Wider than the heading and the step's padding, so the line takes the
        // heading's full width, which is one word too narrow for it.
        try await checkLastLine(width: 600, words: 13)
    }

    @Test("a narrow window's step leaves no word alone under its headline")
    func aNarrowWindowsStepLeavesNoWordAloneUnderItsHeadline() async throws {
        // The line fits the heading's full width, and the window leaves the
        // heading one word less than it.
        try await checkLastLine(width: 364, words: 9)
    }

    /// Hosts a step whose line has `words` words in a window `width` points
    /// wide, and checks that the line stays inside the step's padding and that
    /// its last line has more than one word.
    private func checkLastLine(width: CGFloat, words: Int) async throws {
        let text = Array(repeating: "word", count: words).joined(separator: " ")
        let size = NSSize(width: width, height: 300)
        try await SnapshotTestSupport.withHostedWindow(
            MacStep("word", text: text) { EmptyView() }
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .first { $0.stringValue == text }
            )
            let box = field.convert(field.bounds, to: host)
            #expect(box.minX >= ThemeSpace.page)
            #expect(box.maxX <= width - ThemeSpace.page)

            let drawn = try lines(in: host, within: box)
            #expect(drawn.count > 1, "the line does not wrap")
            let last = try #require(drawn.last)
            let word = ("word" as NSString)
                .size(withAttributes: [.font: ThemeText.body.nsFont])
                .width
            #expect(
                last > word * 1.5,
                "the last line is \(last) points wide and a word \(word)"
            )
        }
    }

    /// The width in points of what each line of text in `box` draws, from the
    /// top line down.
    private func lines(in host: NSView, within box: NSRect) throws -> [CGFloat]
    {
        let bitmap = try SnapshotTestSupport.bitmap(of: host, in: box)
        let scale = CGFloat(bitmap.pixelsWide) / box.width
        var lines: [CGFloat] = []
        var line: (left: Int, right: Int)?
        // One row past the last, which is blank and ends the last line.
        for y in 0...bitmap.pixelsHigh {
            let inked =
                try y < bitmap.pixelsHigh
                ? (0..<bitmap.pixelsWide)
                    .filter { x in
                        try #require(bitmap.colorAt(x: x, y: y))
                            .alphaComponent > 0
                    }
                : []
            if let first = inked.first, let last = inked.last {
                line = (
                    min(first, line?.left ?? first),
                    max(last, line?.right ?? last)
                )
            }
            else if let ended = line {
                lines.append(CGFloat(ended.right - ended.left + 1) / scale)
                line = nil
            }
        }
        return lines
    }
}
