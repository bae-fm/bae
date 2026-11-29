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
/// role that names none keeps its font's own line height. On iOS, gives each
/// line the line height of the role's Dynamic Type style at the person's text
/// size, its spare height half above the words and half below, as the boards
/// draw it.
private struct ThemeTextLine: ViewModifier {
    let text: ThemeText

    #if os(iOS)
        @Environment(\.dynamicTypeSize)
        private var dynamicTypeSize
    #endif

    func body(content: Content) -> some View {
        #if os(macOS)
            lined(content.tracking(text.macOSTracking))
        #else
            let spare = text.iOSSpareLineHeight(
                at: UITraitCollection(
                    preferredContentSizeCategory: UIContentSizeCategory(
                        dynamicTypeSize
                    )
                )
            )
            // SwiftUI puts the spacing between lines only, so half of it goes
            // above the first line and half below the last.
            content
                .lineSpacing(spare)
                .padding(.vertical, spare / 2)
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

    /// The weight AppKit draws a font at.
    public typealias PlatformFontWeight = NSFont.Weight
#else
    import UIKit

    /// The weight UIKit draws a font at.
    public typealias PlatformFontWeight = UIFont.Weight
#endif

extension ThemeText {
    /// The role's weight as AppKit or UIKit draws it.
    public var platformWeight: PlatformFontWeight {
        switch weight {
        case .ultraLight: .ultraLight
        case .thin: .thin
        case .light: .light
        case .medium: .medium
        case .semibold: .semibold
        case .bold: .bold
        case .heavy: .heavy
        case .black: .black
        default: .regular
        }
    }
}

#if os(macOS)
    extension ThemeText {
        /// The role as an AppKit font, for AppKit text fields and drawing.
        public var nsFont: NSFont {
            monospaced
                ? .monospacedSystemFont(
                    ofSize: macOSSize,
                    weight: platformWeight
                )
                : .systemFont(ofSize: macOSSize, weight: platformWeight)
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

#if os(iOS)
    extension ThemeText {
        /// The role as a UIKit font, for UIKit labels: its Dynamic Type
        /// style's size at the person's text size, in the role's weight and
        /// design. A label that draws it sets
        /// `adjustsFontForContentSizeCategory` to follow a change of the
        /// text size.
        public var uiFont: UIFont {
            UIFontMetrics(forTextStyle: uiTextStyle).scaledFont(for: largeFont)
        }

        /// The height of one line of the role at the person's text size, as
        /// the boards draw it: its Dynamic Type style's line height. A UIKit
        /// label that draws the role is this tall for each line.
        public var uiLineHeight: CGFloat {
            UIFontMetrics(forTextStyle: uiTextStyle).scaledValue(for: iOSLine)
        }

        /// How much taller the role's line is than its font's own line at
        /// `traits`' text size.
        func iOSSpareLineHeight(at traits: UITraitCollection) -> CGFloat {
            let metrics = UIFontMetrics(forTextStyle: uiTextStyle)
            let font = metrics.scaledFont(
                for: largeFont,
                compatibleWith: traits
            )
            let line = metrics.scaledValue(for: iOSLine, compatibleWith: traits)
            return max(0, line - font.lineHeight)
        }

        /// The role's font at the default (Large) text size.
        private var largeFont: UIFont {
            let style = uiTextStyle
            let size =
                UIFont.preferredFont(
                    forTextStyle: style,
                    compatibleWith: UITraitCollection(
                        preferredContentSizeCategory: .large
                    )
                )
                .pointSize
            let font =
                monospaced
                ? UIFont.monospacedSystemFont(
                    ofSize: size,
                    weight: platformWeight
                )
                : UIFont.systemFont(ofSize: size, weight: platformWeight)
            return font
        }

        private var uiTextStyle: UIFont.TextStyle {
            switch iOSStyle {
            case .largeTitle: .largeTitle
            case .title: .title1
            case .title2: .title2
            case .title3: .title3
            case .headline: .headline
            case .subheadline: .subheadline
            case .callout: .callout
            case .footnote: .footnote
            case .caption: .caption1
            case .caption2: .caption2
            case .body: .body
            // theme-gen accepts only the styles above; a style a later
            // SwiftUI adds reads as body.
            @unknown default: .body
            }
        }
    }
#endif
