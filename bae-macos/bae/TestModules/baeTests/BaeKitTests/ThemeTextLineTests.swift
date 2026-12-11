import AppKit
import BaeKit
import SwiftUI
import Testing

/// Text in a role that names a line height takes that height for each line, and
/// has its baseline where the boards draw it.
@MainActor
@Suite("Theme text lines")
struct ThemeTextLineTests {
    private func height(of role: ThemeText, lines: Int) throws -> CGFloat {
        let text = Array(repeating: "Line", count: lines)
            .joined(separator: "\n")
        let host = NSHostingView(
            rootView: Text(verbatim: text)
                .themeText(role)
                .fixedSize()
        )
        return host.fittingSize.height
    }

    @Test(
        "lines are as tall as the role's line height",
        arguments: [ThemeText.detail, .body, .strong, .alertMessage]
    )
    func linesAreTheRolesHeight(role: ThemeText) throws {
        // A role with no line height keeps its font's own.
        guard let line = role.macOSLine else { return }
        for lines in 1...4 {
            let height = try height(of: role, lines: lines)
            #expect(
                abs(height - line * CGFloat(lines)) < 0.01,
                "\(lines) lines are \(height) high, not \(line * CGFloat(lines))"
            )
        }
    }

    /// The y of the bottom of an "H" set in `role`, in points from the top
    /// of its line, drawn at two pixels per point: where the role's baseline
    /// is.
    private func baseline(of role: ThemeText) throws -> CGFloat {
        // SwiftUI rounds positions to the display scale's pixels, so the
        // layout takes the scale the picture is drawn at, not the scale of
        // the Mac's screen.
        let host = NSHostingView(
            rootView: Text(verbatim: "H")
                .themeText(role)
                .foregroundStyle(.black)
                .fixedSize()
                .environment(\.displayScale, 2)
        )
        let size = host.fittingSize
        host.frame = CGRect(origin: .zero, size: size)
        // A window that is never shown, so the view lays out and draws.
        let window = NSWindow(
            contentRect: host.frame,
            styleMask: .borderless,
            backing: .buffered,
            defer: true
        )
        window.contentView = host
        host.layoutSubtreeIfNeeded()
        let rep = try #require(
            NSBitmapImageRep(
                bitmapDataPlanes: nil,
                pixelsWide: Int((size.width * 2).rounded(.up)),
                pixelsHigh: Int(size.height * 2),
                bitsPerSample: 8,
                samplesPerPixel: 4,
                hasAlpha: true,
                isPlanar: false,
                colorSpaceName: .deviceRGB,
                bytesPerRow: 0,
                bitsPerPixel: 0
            )
        )
        rep.size = size
        host.cacheDisplay(in: host.bounds, to: rep)
        var bottom: Int?
        for row in 0..<rep.pixelsHigh {
            for column in 0..<rep.pixelsWide {
                let color = try #require(rep.colorAt(x: column, y: row))
                if color.alphaComponent > 0.4 {
                    bottom = row
                    break
                }
            }
        }
        return (CGFloat(try #require(bottom)) + 1) / 2
    }

    /// Each role with the baseline Chrome gives it, read from a picture of a
    /// page that sets an "H" in the role's font and line height. For the mono
    /// role the page loads SF Mono as the boards do.
    @Test(
        "each role's baseline is where the boards' browser puts it",
        arguments: [
            (ThemeText.display, 44.5), (.hero, 28.5), (.title, 21.5),
            (.figure, 21.5), (.heading, 15), (.contentTitle, 16.5),
            (.rowTitle, 13), (.strong, 13), (.body, 13), (.detail, 11),
            (.alertMessage, 11), (.cell, 11), (.fine, 10), (.chip, 10.5),
            (.eyebrow, 11), (.mono, 11.5),
        ] as [(ThemeText, CGFloat)]
    )
    func baselineIsTheBrowsers(role: ThemeText, expected: CGFloat) throws {
        let baseline = try baseline(of: role)
        #expect(
            baseline == expected,
            "the baseline is \(baseline) points down, not \(expected)"
        )
    }
}
