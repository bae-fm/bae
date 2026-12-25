import AppKit
import BaeKit
import Testing

extension SnapshotTestSupport {
    /// Expects `editor`, in `window`, to select its text and point its caret
    /// in `accent`.
    @MainActor
    static func expectColours(
        of editor: NSTextView,
        in window: NSWindow,
        are accent: AccentChoice
    ) throws {
        let selection = try #require(
            editor.selectedTextAttributes[.backgroundColor] as? NSColor
        )
        var colours: [NSColor?] = []
        window.effectiveAppearance.performAsCurrentDrawingAppearance {
            colours = [
                selection, accent.textSelectionColor,
                editor.insertionPointColor, accent.appKitColor,
            ]
            .map { $0.usingColorSpace(.sRGB) }
        }
        #expect(colours[0] == colours[1])
        #expect(colours[2] == colours[3])
    }
}
