import SwiftUI

/// What a chip or notice says about its subject, and the colour that says it.
/// Info, like the accent tone, draws in the person's accent; so do uploads and
/// pins, which have no tone of their own.
public enum StatusTone: Sendable, Equatable {
    case neutral
    case accent
    case info
    case success
    case warning
    case danger

    /// The text, glyph and outline colour.
    public var color: Color {
        switch self {
        case .neutral: Theme.textSecondary
        case .accent: Theme.accent
        case .info: Theme.accent
        case .success: Theme.success
        case .warning: Theme.warning
        case .danger: Theme.danger
        }
    }

    /// The glyph's colour: success, warning and danger have their own icon
    /// token, since a filled shape wants a different weight than text; the
    /// rest draw in `color`.
    public var iconColor: Color {
        switch self {
        case .success: Theme.successIcon
        case .warning: Theme.warningIcon
        case .danger: Theme.dangerIcon
        case .neutral, .accent, .info: color
        }
    }

    /// The fill of a filled notice: success, warning and danger have their
    /// own, a pale tone in light mode and the neutral fill in dark; info has
    /// the accent's tint in light mode and the neutral fill in dark; the tones
    /// with no glyph keep their tint.
    public func noticeFill(in scheme: ColorScheme) -> Color {
        switch self {
        case .info:
            scheme == .dark
                ? StatusTone.neutral.fill : StatusTone.accent.fill
        case .success: Theme.successNotice
        case .warning: Theme.warningNotice
        case .danger: Theme.dangerNotice
        case .neutral, .accent: fill
        }
    }

    /// Whether a filled notice draws this tone's text in `Theme.onNotice`, as
    /// it has its own fill.
    public var hasNoticeFill: Bool {
        symbol != nil
    }

    /// The fill behind the tone's own text.
    public var fill: Color {
        color.opacity(ThemeOpacity.tint)
    }

    /// The tone's glyph: always an outline.
    public var symbol: String? {
        switch self {
        case .info: "info.circle"
        case .success: "checkmark.circle"
        case .warning: "exclamationmark.circle"
        case .danger: "exclamationmark.circle"
        case .neutral, .accent: nil
        }
    }
}

/// How a notice sits in its place.
public enum NoticeLook: Sendable, Equatable {
    /// Padded and filled with the tone's notice colour, its text in
    /// `onNotice`.
    case filled
    /// No fill, in the screen's own text, with an outline glyph.
    case quiet
    /// A view that failed whole: in the middle of the space it is given, a
    /// grey outline glyph in front of a title in primary text, the buttons in
    /// secondary text in a row under it. No fill.
    case centered
    /// The centred layout on the image viewer's dark stage, in the stage's own
    /// text colours.
    case centeredOnStage
}

extension NoticeLook {
    /// The colour of the notice's secondary words, such as a subtitle. On a
    /// fill, grey is the primary text made see-through, so it takes the
    /// fill's tint, as the boards draw it; the looks with no fill keep the
    /// plain secondary text.
    public var secondaryText: Color {
        switch self {
        case .filled: Theme.textPrimary.opacity(0.72)
        case .quiet, .centered: Theme.textSecondary
        case .centeredOnStage: Theme.onFillSecondary
        }
    }
}
