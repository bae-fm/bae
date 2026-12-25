import SwiftUI

extension View {
    /// Sets text in a theme text role: its font and, on macOS, the letter
    /// spacing and line height the role gives it. On iOS the role takes its
    /// Dynamic Type style's size and line height and keeps its weight; the
    /// role's letter spacing is in macOS points, and the design system's iOS
    /// text sets none.
    public func themeText(_ text: ThemeText) -> some View {
        font(text.font)
            .modifier(ThemeTextLine(text: text, line: text))
    }

    /// Sets text in the theme text role `text` with the line height of the
    /// role `line`, as a board sets a value in one role's type at another's
    /// line height. On iOS it is `themeText(text)`.
    public func themeText(_ text: ThemeText, line: ThemeText) -> some View {
        font(text.font)
            .modifier(ThemeTextLine(text: text, line: line))
    }
}

/// On macOS, gives text the letter spacing of its role and the line height
/// the role names, if any: each line is that tall, and so is a single line,
/// with its baseline where the boards put it. A role that names none keeps
/// its font's own line height. On iOS, gives each
/// line the line height of the role's Dynamic Type style at the person's text
/// size, so that n lines are exactly n times that tall, with the spare height
/// half above the words and half below, as the boards draw it.
private struct ThemeTextLine: ViewModifier {
    let text: ThemeText
    /// The role whose line height each line takes, on macOS.
    let line: ThemeText

    #if os(iOS)
        @Environment(\.dynamicTypeSize)
        private var dynamicTypeSize
        @Environment(\.pixelLength)
        private var pixelLength
    #endif

    func body(content: Content) -> some View {
        #if os(macOS)
            lined(content.tracking(text.macOSTracking))
        #else
            let spare = text.iOSSpareHeight(
                at: UITraitCollection(
                    preferredContentSizeCategory: UIContentSizeCategory(
                        dynamicTypeSize
                    )
                ),
                pixelLength: pixelLength
            )
            content
                .lineSpacing(spare.betweenLines)
                .padding(.vertical, spare.aroundWords / 2)
        #endif
    }

    #if os(macOS)
        @ViewBuilder
        private func lined(_ content: some View) -> some View {
            if let line = line.macOSLine {
                let natural = text.swiftUILine
                // SwiftUI puts the spacing between lines only, so one more
                // goes around the whole text, and n lines are n times the
                // line high. The share of it above the first line, which can
                // be negative, puts the baseline where the board's is.
                let spacing = max(0, line - natural.height)
                let above = text.boardBaseline(in: line) - natural.baseline
                content
                    .lineSpacing(spacing)
                    .padding(.top, above)
                    .padding(.bottom, spacing - above)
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
        weight.platformWeight
    }
}

extension Font.Weight {
    /// The weight as AppKit or UIKit draws it.
    public var platformWeight: PlatformFontWeight {
        switch self {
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
            if monospaced {
                .monospacedSystemFont(
                    ofSize: macOSSize,
                    weight: platformWeight
                )
            }
            else if weight == .heavy {
                .system(size: macOSSize, weightAxis: cssWeight)
            }
            else {
                .systemFont(ofSize: macOSSize, weight: platformWeight)
            }
        }

        /// `nsFont` with its digits each as wide as the others.
        public var tabularNSFont: NSFont {
            let font = nsFont
            let descriptor = font.fontDescriptor.addingAttributes([
                .featureSettings: [
                    [
                        NSFontDescriptor.FeatureKey.typeIdentifier:
                            kNumberSpacingType,
                        NSFontDescriptor.FeatureKey.selectorIdentifier:
                            kMonospacedNumbersSelector,
                    ]
                ]
            ])
            guard
                let tabular = NSFont(
                    descriptor: descriptor,
                    size: font.pointSize
                )
            else {
                preconditionFailure("A font makes its own tabular digits")
            }
            return tabular
        }
    }

    extension ThemeText {
        /// Where the boards' browser puts the baseline of a line `line`
        /// points tall, in points below the line's top.
        ///
        /// This is what Chrome's engine, Blink, does on macOS. It rounds the
        /// font's ascent and descent each to a whole pixel
        /// (`FontMetrics::AscentDescentWithHacks`) and gives the top of the
        /// line half of what they leave of it, rounded down to a whole pixel
        /// (`CalculateLeadingSpace`). The boards are drawn at two pixels per
        /// point, and Blink lays out in those pixels.
        fileprivate func boardBaseline(in line: CGFloat) -> CGFloat {
            let pixelsPerPoint: CGFloat = 2
            let font = boardFont
            let ascent = (font.ascent * pixelsPerPoint).rounded()
            let descent = (font.descent * pixelsPerPoint).rounded()
            let spare = line * pixelsPerPoint - ascent - descent
            return ((spare / 2).rounded(.down) + ascent) / pixelsPerPoint
        }

        /// The ascent and descent, in points, of the font the boards draw
        /// the role in. Monospaced text is SF Mono there, loaded from the
        /// font files in Terminal.app, which give an ascent of 1950 and a
        /// descent of 494 of their 2048 units to the em. The system's
        /// monospaced font, which the app draws in, has another ascent and
        /// descent.
        private var boardFont: (ascent: CGFloat, descent: CGFloat) {
            guard monospaced else {
                return (nsFont.ascender, -nsFont.descender)
            }
            return (macOSSize * 1950 / 2048, macOSSize * 494 / 2048)
        }

        /// One line of the role as `themeText` lays it out: how tall it is,
        /// and how far below its top the baseline is. A line height the role
        /// names puts the baseline where the board's is, and the line is as
        /// tall as that height, or as the font's own line when that is
        /// taller.
        @MainActor
        public var macOSLineBox: (height: CGFloat, baseline: CGFloat) {
            let natural = swiftUILine
            guard let line = macOSLine else { return natural }
            return (max(line, natural.height), boardBaseline(in: line))
        }

        /// One line of the role's font as SwiftUI lays it out with no line
        /// height set: how tall it is, and how far below its top the
        /// baseline is. The line is taller than `NSLayoutManager`'s: at 11
        /// and 11.5 points SwiftUI's line is 14 and AppKit's is 13.
        @MainActor
        fileprivate var swiftUILine: (height: CGFloat, baseline: CGFloat) {
            if let known = Lines.measured[font] { return known }
            let host = NSHostingView(rootView: Text(verbatim: "Ag").font(font))
            let line = (
                height: host.fittingSize.height,
                baseline: host.firstBaselineOffsetFromTop
            )
            Lines.measured[font] = line
            return line
        }
    }

    @MainActor
    private enum Lines {
        static var measured: [Font: (height: CGFloat, baseline: CGFloat)] = [:]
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

        /// The font SwiftUI draws the role's text in at `traits`' text size:
        /// its Dynamic Type style's size there. At some sizes it is larger
        /// than `uiFont`, which `UIFontMetrics` scales from the default size.
        public func swiftUIFont(compatibleWith traits: UITraitCollection)
            -> UIFont
        {
            font(ofSize: styleSize(at: traits))
        }

        /// The height of one line of the role at the person's text size, as
        /// the boards draw it: its Dynamic Type style's line height. A UIKit
        /// label that draws the role is this tall for each line.
        public var uiLineHeight: CGFloat {
            UIFontMetrics(forTextStyle: uiTextStyle).scaledValue(for: iOSLine)
        }

        /// What the role's line height adds to the words at `traits`' text
        /// size. SwiftUI puts its spacing between lines only, at the font's
        /// own line height, and rounds the height of all the words up to a
        /// whole display pixel of `pixelLength` points. So the space between
        /// two lines is measured from the font's own line, and the space
        /// around the words from that line rounded up.
        func iOSSpareHeight(
            at traits: UITraitCollection,
            pixelLength: CGFloat
        ) -> (betweenLines: CGFloat, aroundWords: CGFloat) {
            let metrics = UIFontMetrics(forTextStyle: uiTextStyle)
            let font = metrics.scaledFont(
                for: largeFont,
                compatibleWith: traits
            )
            let line = metrics.scaledValue(for: iOSLine, compatibleWith: traits)
            let rounded =
                (font.lineHeight / pixelLength).rounded(.up) * pixelLength
            return (
                betweenLines: max(0, line - font.lineHeight),
                aroundWords: max(0, line - rounded)
            )
        }

        /// The role's font at the default (Large) text size.
        private var largeFont: UIFont {
            font(
                ofSize: styleSize(
                    at: UITraitCollection(preferredContentSizeCategory: .large)
                )
            )
        }

        /// The point size of the role's Dynamic Type style at `traits`' text
        /// size.
        private func styleSize(at traits: UITraitCollection) -> CGFloat {
            UIFont.preferredFont(
                forTextStyle: uiTextStyle,
                compatibleWith: traits
            )
            .pointSize
        }

        /// The role's weight and design at `size` points.
        private func font(ofSize size: CGFloat) -> UIFont {
            monospaced
                ? UIFont.monospacedSystemFont(
                    ofSize: size,
                    weight: platformWeight
                )
                : UIFont.systemFont(ofSize: size, weight: platformWeight)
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
