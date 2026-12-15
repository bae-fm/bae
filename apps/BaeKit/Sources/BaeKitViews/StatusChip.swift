import BaeKit
import SwiftUI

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
    private let textSize: ThemeText?
    private let name: Text?

    /// `muted` draws the glyph in the grey of the words beside it (secondary
    /// text), for a failure that should not call attention to itself. `name`
    /// is what VoiceOver reads for a glyph with no words beside it; with none,
    /// VoiceOver skips the glyph. `weight` draws the glyph at that weight in
    /// place of its font's. `textSize` sizes it to the named text role.
    public init(
        _ tone: StatusTone,
        muted: Bool = false,
        weight: Font.Weight? = nil,
        textSize: ThemeText? = nil,
        name: Text? = nil
    ) {
        self.tone = tone
        self.muted = muted
        self.weight = weight
        self.textSize = textSize
        self.name = name
    }

    public var body: some View {
        Group {
            if let symbol = tone.symbol {
                let image = sized(Image(systemName: symbol))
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

    @ViewBuilder
    private func sized(_ image: Image) -> some View {
        if let textSize {
            image.font(textSize.font)
        }
        else {
            image
        }
    }

    /// The glyph carries the tone in both modes: its icon colour, or the
    /// grey of the words beside it when muted.
    private var color: Color {
        muted ? Theme.textSecondary : tone.iconColor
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
