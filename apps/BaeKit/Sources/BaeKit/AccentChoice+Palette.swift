import SwiftUI

#if os(macOS)
    import AppKit
#endif

extension AccentChoice {
    public func color(in scheme: ColorScheme) -> Color {
        scheme == .dark ? colors.dark : colors.light
    }

    /// The accent's swatch colour, which a chosen checkbox is filled with.
    public var fillColor: Color {
        colors.fill
    }

    /// The fill behind white button labels.
    public var buttonColor: Color {
        colors.selection
    }
}

#if os(macOS)
    extension AccentChoice {
        /// The accent for AppKit to draw with, resolved in the light or dark
        /// appearance of whatever draws it.
        public var appKitColor: NSColor {
            NSColor(name: nil) { appearance in
                NSColor(color(in: Self.scheme(of: appearance)))
            }
        }

        /// The fill behind text selected in a field: the accent mixed 29.8%
        /// into grey #5A5A5A in dark and into white in light, as macOS mixes
        /// its own accents and as the boards draw it.
        public var textSelectionColor: NSColor {
            NSColor(name: nil) { appearance in
                let scheme = Self.scheme(of: appearance)
                let ground =
                    scheme == .dark ? Color(white: 90.0 / 255) : Color.white
                return NSColor(
                    ground.mix(with: color(in: scheme), by: 0.298, in: .device)
                )
            }
        }

        private static func scheme(of appearance: NSAppearance) -> ColorScheme {
            appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
                ? .dark : .light
        }
    }
#endif

extension AccentChoice {
    /// The text and glyphs that sit on `fillColor`.
    public var onAccentFillColor: Color {
        colors.onFill
    }
}
