import BaeKit
import BaeKitViews
import SwiftUI

/// A loose paragraph between boxes: 11.5 over 14 in secondary text, starting
/// where a box's row labels start, with the 2pt the design system gives it
/// above its text (the section's 6pt gap makes 8).
public struct MacNote: View {
    @CountsBody(MacNote.self)
    private var countsBody

    private let text: Text

    public init(_ text: LocalizedStringKey) {
        self.text = Text(text)
    }

    public init(_ text: Text) {
        self.text = text
    }

    public var body: some View {
        text
            .noteText(above: ThemeSpace.line)
            .countsLayout(countsBody)
    }
}

extension View {
    /// Sets a note's text: secondary detail text starting where a box's row
    /// labels start, with `above` of space over it.
    public func noteText(above: CGFloat) -> some View {
        themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .padding(.horizontal, RowMetrics.inset)
            .padding(.top, above)
            .fixedSize(horizontal: false, vertical: true)
    }
}
