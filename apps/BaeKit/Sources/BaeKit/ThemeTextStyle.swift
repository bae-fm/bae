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
                at: dynamicTypeSize,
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
        /// The role as a UIKit font at the text size `size`, for UIKit labels
        /// and for measuring words: its Dynamic Type style's size there, in
        /// the role's weight and design. SwiftUI draws the role's text at
        /// this size.
        public func uiFont(at size: DynamicTypeSize) -> UIFont {
            let points =
                UIFont.preferredFont(
                    forTextStyle: uiTextStyle,
                    compatibleWith: traits(at: size)
                )
                .pointSize
            return monospaced
                ? UIFont.monospacedSystemFont(
                    ofSize: points,
                    weight: platformWeight
                )
                : UIFont.systemFont(ofSize: points, weight: platformWeight)
        }

        /// The height of one line of the role at the text size `size`, as the
        /// boards draw it: its Dynamic Type style's line height. A UIKit label
        /// that draws the role is this tall for each line.
        public func uiLineHeight(at size: DynamicTypeSize) -> CGFloat {
            UIFontMetrics(forTextStyle: uiTextStyle)
                .scaledValue(
                    for: iOSLine,
                    compatibleWith: traits(at: size)
                )
        }

        /// The space between two lines of the role at the text size `size`:
        /// what its line height adds to the font's own line.
        public func uiLineSpacing(at size: DynamicTypeSize) -> CGFloat {
            max(0, uiLineHeight(at: size) - uiFont(at: size).lineHeight)
        }

        /// How tall one line of the role is as `themeText` lays it out at the
        /// text size `size`: its line height, or the font's own line rounded
        /// up to a display pixel of `pixelLength` points when that is taller.
        public func iOSLineBoxHeight(
            at size: DynamicTypeSize,
            pixelLength: CGFloat
        ) -> CGFloat {
            max(
                uiLineHeight(at: size),
                iOSFontLineHeight(at: size, pixelLength: pixelLength)
            )
        }

        /// The font's own line of the role at the text size `size`, rounded up
        /// to a display pixel of `pixelLength` points.
        private func iOSFontLineHeight(
            at size: DynamicTypeSize,
            pixelLength: CGFloat
        ) -> CGFloat {
            let fontLine = uiFont(at: size).lineHeight
            return (fontLine / pixelLength).rounded(.up) * pixelLength
        }

        /// What the role's line height adds to the words at the text size
        /// `size`. SwiftUI puts its spacing between lines only, at the font's
        /// own line height, and rounds the height of all the words up to a
        /// whole display pixel of `pixelLength` points. So the space between
        /// two lines is measured from the font's own line, and the space
        /// around the words from that line rounded up.
        func iOSSpareHeight(
            at size: DynamicTypeSize,
            pixelLength: CGFloat
        ) -> (betweenLines: CGFloat, aroundWords: CGFloat) {
            let line = uiLineHeight(at: size)
            let fontLine = iOSFontLineHeight(at: size, pixelLength: pixelLength)
            return (
                betweenLines: uiLineSpacing(at: size),
                aroundWords: max(0, line - fontLine)
            )
        }

        /// The traits of the text size `size`, which UIKit's font functions
        /// read.
        private func traits(at size: DynamicTypeSize) -> UITraitCollection {
            UITraitCollection(
                preferredContentSizeCategory: UIContentSizeCategory(size)
            )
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
