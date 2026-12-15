import BaeKit
import BaeKitViews
import SwiftUI

/// Text someone may want to paste elsewhere, such as the address a Subsonic
/// app connects to: selectable, with a copy button after it that shows while
/// the pointer is over the text (`hover`), or while the button has keyboard
/// focus. The button keeps its place while hidden, so the text never moves.
/// Copying puts the text on the pasteboard and says nothing; the text is
/// right there.
struct MacCopyText: View {
    @CountsBody(MacCopyText.self)
    private var countsBody

    let text: String
    /// Words that follow the text but aren't copied, such as which network an
    /// address is on.
    var after: String?
    var hover = false
    let copy: @MainActor (String) -> Void

    @FocusState
    private var buttonFocused: Bool

    var body: some View {
        HStack(spacing: ThemeSpace.inline) {
            Text(verbatim: text)
                .textSelection(.enabled)
            if let after {
                Text(verbatim: after)
            }
            Button {
                copy(text)
            } label: {
                // Only the glyph hides: a button at opacity 0 leaves the
                // accessibility tree, and VoiceOver has to reach it.
                Image(systemName: "doc.on.doc")
                    .themeIcon(.small)
                    .opacity(hover || buttonFocused ? 1 : 0)
                    // The board's 16 pt square for the glyph.
                    .frame(width: 16, height: 16)
                    .contentShape(Rectangle())
            }
            .buttonStyle(IconHoverButtonStyle().accentFocus())
            .focused($buttonFocused)
            .accessibilityLabel(Text("Copy"))
        }
        // An address is one line: it never breaks at its punctuation.
        .lineLimit(1)
        .fixedSize()
        .countsLayout(countsBody)
    }
}

/// A `MacCopyText` that follows the pointer: its copy button shows while the
/// pointer is over it.
public struct HoverCopyText: View {
    @CountsBody(HoverCopyText.self)
    private var countsBody

    let text: String
    var after: String?
    let copy: @MainActor (String) -> Void

    @State
    private var hovering = false

    public init(
        text: String,
        after: String? = nil,
        copy: @escaping @MainActor (String) -> Void
    ) {
        self.text = text
        self.after = after
        self.copy = copy
    }

    public var body: some View {
        MacCopyText(text: text, after: after, hover: hovering, copy: copy)
            .onHover { hovering = $0 }
            .countsLayout(countsBody)
    }
}
