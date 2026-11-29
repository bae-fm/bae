import SwiftUI

extension View {
    /// Sets text in a theme text role: its font and, on macOS, the letter
    /// spacing and line height the role gives it. On iOS the role takes its
    /// Dynamic Type style's size and line height and keeps its weight; the
    /// role's letter spacing is in macOS points, and the design system's iOS
    /// text sets none.
    public func themeText(_ text: ThemeText) -> some View {
        font(text.font)
            .modifier(ThemeTextLine(text: text))
    }
}

/// On macOS, gives text the letter spacing of its role and the line height
/// the role names, if any: each line is that tall, and so is a single line. A
/// role that names none keeps its font's own line height.
private struct ThemeTextLine: ViewModifier {
    let text: ThemeText

    func body(content: Content) -> some View {
        #if os(macOS)
            lined(content.tracking(text.macOSTracking))
        #else
            content
        #endif
    }

    #if os(macOS)
        @ViewBuilder
        private func lined(_ content: some View) -> some View {
            if let line = text.macOSLine {
                // SwiftUI puts the spacing between lines only, so the first
                // line gets it above, and n lines are n times the line high.
                // The board's line holds the spare height above the words.
                let natural = text.swiftUILineHeight
                let spacing = max(0, line - natural)
                // A line SwiftUI already makes as tall as the role's has no
                // spare height. The board's line still splits what the font's
                // whole-point ascent and descent leave of it, half above the
                // words and half below, where SwiftUI's holds all of it
                // above: mono 12's baseline is 12.47 points down SwiftUI's
                // 15 point line and 12 down the board's.
                let font = text.nsFont
                let ascent = font.ascender.rounded()
                let descent = (-font.descender).rounded()
                let above =
                    line == natural
                    ? (line - ascent - descent) / 2 + ascent
                        - (natural + font.descender)
                    : 0
                content
                    .lineSpacing(spacing)
                    .padding(.top, spacing + above)
                    .padding(.bottom, -above)
                    .frame(minHeight: line)
            }
            else {
                content
            }
        }
    #endif
}

extension View {
    /// Sizes an SF Symbol to a theme icon role.
    public func themeIcon(_ icon: ThemeIcon) -> some View {
        font(icon.font)
    }
}

#if os(macOS)
    import AppKit

    extension ThemeText {
        /// The role as an AppKit font, for AppKit text fields and drawing.
        public var nsFont: NSFont {
            monospaced
                ? .monospacedSystemFont(ofSize: macOSSize, weight: nsWeight)
                : .systemFont(ofSize: macOSSize, weight: nsWeight)
        }

        public var nsWeight: NSFont.Weight {
            switch weight {
            case .thin: .thin
            case .medium: .medium
            case .semibold: .semibold
            case .bold: .bold
            case .heavy: .heavy
            default: .regular
            }
        }
    }

    extension ThemeText {
        /// The height SwiftUI lays out for one line of the role's font with
        /// no line height set. It is taller than `NSLayoutManager`'s: at 11
        /// and 11.5 points SwiftUI's line is 14 and AppKit's is 13.
        @MainActor
        var swiftUILineHeight: CGFloat {
            if let known = LineHeights.measured[font] { return known }
            let height = NSHostingView(
                rootView: Text(verbatim: "Ag").font(font)
            )
            .fittingSize.height
            LineHeights.measured[font] = height
            return height
        }
    }

    @MainActor
    private enum LineHeights {
        static var measured: [Font: CGFloat] = [:]
    }

    extension NSFont {
        /// The height of one line of this font with no line height set.
        public var naturalLineHeight: CGFloat {
            NSLayoutManager().defaultLineHeight(for: self)
        }
    }
#endif
