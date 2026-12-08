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
    var hasNoticeFill: Bool {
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

/// A tone's glyph, an outline, in the tone's icon colour; nothing
/// for a tone with no glyph. The token carries the calmer danger: still red,
/// quieter beside a warning's amber. VoiceOver gets no name from the symbol:
/// the words beside the glyph say what it means, or the caller's `name` does
/// where the glyph stands alone.
public struct StatusGlyph: View {
    @CountsBody(StatusGlyph.self)
    private var countsBody

    private let tone: StatusTone
    private let muted: Bool
    private let weight: Font.Weight?
    private let name: Text?

    /// `muted` draws the glyph in the grey of the words beside it (secondary
    /// text), for a failure that should not call attention to itself. `name`
    /// is what VoiceOver reads for a glyph with no words beside it; with none,
    /// VoiceOver skips the glyph. `weight` draws the glyph at that weight in
    /// place of its font's.
    public init(
        _ tone: StatusTone,
        muted: Bool = false,
        weight: Font.Weight? = nil,
        name: Text? = nil
    ) {
        self.tone = tone
        self.muted = muted
        self.weight = weight
        self.name = name
    }

    public var body: some View {
        Group {
            if let symbol = tone.symbol {
                let image = Image(systemName: symbol)
                    .fontWeight(weight)
                    .foregroundStyle(color)
                if let name {
                    image.accessibilityLabel(name)
                }
                else {
                    image.accessibilityHidden(true)
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// The glyph carries the tone in both modes: its icon colour, or the
    /// grey of the words beside it when muted.
    private var color: Color {
        muted ? Theme.textSecondary : tone.iconColor
    }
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

extension View {
    /// Pads the content as a notice in its tone, and in the filled look fills
    /// and rounds it; the quiet look has no fill and pads only above and
    /// below, the row it sits in insetting it at the sides.
    /// The centred looks have no fill and fill the space they are given: the
    /// view they replace, or 300 points where it has none, which no theme
    /// size gives. On the stage they take that space as it is.
    @ViewBuilder
    func notice(_ tone: StatusTone, look: NoticeLook = .filled)
        -> some View
    {
        switch look {
        case .filled:
            padding(ThemeSpace.group)
                .modifier(NoticeFill(tone: tone))
                .foregroundStyle(
                    tone.hasNoticeFill ? Theme.onNotice : Theme.textPrimary
                )
        case .quiet:
            padding(.vertical, ThemeSpace.related + ThemeSpace.line)
        case .centered:
            padding(ThemeSpace.section)
                .frame(
                    maxWidth: .infinity,
                    minHeight: 300,
                    maxHeight: .infinity
                )
        case .centeredOnStage:
            frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    /// Sets the content on a card: the surface, rounded, with no edge, as the
    /// design system's box is; an elevated card floats over other content with
    /// a shadow.
    public func card(elevated: Bool = false) -> some View {
        let face = RoundedRectangle(cornerRadius: ThemeRadius.card)
        return clipShape(face)
            .background {
                if elevated {
                    ShadowedFace(
                        cornerRadius: ThemeRadius.card,
                        blur: ThemeSpace.group,
                        offset: ThemeSpace.compact
                    )
                }
                else {
                    face.fill(Theme.surface)
                }
            }
    }
}

/// A filled notice's rounded fill, which follows the appearance it is drawn in.
private struct NoticeFill: ViewModifier {
    let tone: StatusTone
    @Environment(\.colorScheme)
    private var scheme

    func body(content: Content) -> some View {
        content.background(
            tone.noticeFill(in: scheme),
            in: RoundedRectangle(cornerRadius: ThemeRadius.control)
        )
    }
}

/// A short label on a tinted fill: a status, a count, a tag or a role.
public struct StatusChip: View {
    @CountsBody(StatusChip.self)
    private var countsBody

    private let label: Text
    private let tone: StatusTone
    private let symbol: String?

    public init(
        _ label: Text,
        tone: StatusTone = .neutral,
        symbol: String? = nil
    ) {
        self.label = label
        self.tone = tone
        self.symbol = symbol
    }

    public init(
        _ key: LocalizedStringKey,
        tone: StatusTone = .neutral,
        symbol: String? = nil
    ) {
        self.init(Text(key), tone: tone, symbol: symbol)
    }

    public init(
        verbatim string: String,
        tone: StatusTone = .neutral,
        symbol: String? = nil
    ) {
        self.init(Text(verbatim: string), tone: tone, symbol: symbol)
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.inline) {
            if let symbol {
                // The label says what the symbol does.
                Image(systemName: symbol)
                    .themeIcon(.chip)
                    .accessibilityHidden(true)
            }
            label
        }
        .chipLook(tone)
        .countsLayout(countsBody)
    }
}

extension View {
    /// Draws the content as a status chip does: small bold text in the tone on
    /// the tone's tinted fill. For a chip whose content is more than one
    /// `Text`, which `StatusChip` takes only one of.
    public func chipLook(_ tone: StatusTone) -> some View {
        modifier(ChipLook(tone: tone))
    }
}

extension EnvironmentValues {
    /// Whether chips sit on a fill of `onFill` text, as in the chosen row of
    /// a sidebar: they then draw in `onFill` text on a faint `onFill` tint,
    /// not in their tone, which the chosen row's fill would swallow.
    @Entry
    public var chipsOnFill = false
}

private struct ChipLook: ViewModifier {
    let tone: StatusTone
    @Environment(\.chipsOnFill)
    private var onFill

    func body(content: Content) -> some View {
        content
            .themeText(.chip)
            .lineLimit(1)
            .foregroundStyle(onFill ? Theme.onFill : tone.color)
            .padding(.horizontal, ThemeSpace.compact)
            .padding(.vertical, ThemeSpace.line)
            .background(
                onFill ? Theme.onFill.opacity(0.18) : tone.fill,
                in: RoundedRectangle(cornerRadius: ThemeRadius.chip)
            )
    }
}
