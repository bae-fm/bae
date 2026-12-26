import BaeKit
import BaeKitViews
import SwiftUI

/// One button of an `IosNotice`: its words and what it does, dimmed and
/// inert while it is `off`, and the destructive choice it asks from itself
/// (`confirmation`), which its action presents.
public struct IosNoticeButton {
    let label: Text
    var off = false
    let confirmation: IosConfirmation?
    let action: () -> Void

    public init(
        label: Text,
        off: Bool = false,
        confirmation: IosConfirmation? = nil,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.off = off
        self.confirmation = confirmation
        self.action = action
    }
}

/// A notice: the tone's glyph, its `title` and the `subtitle` under it, and
/// its buttons under the words: the primary a plain button in the accent, and
/// the secondary before it, neutral beside a primary and plain alone. `look` draws it
/// on the tone's fill (`filled`), with no fill (`quiet`), or in the middle of
/// what failed whole (`centered`), where the primary button is a tinted one
/// beside the secondary, or so on the gallery's dark stage
/// (`centeredOnStage`), in the stage's text colours. `onDismiss` ends the
/// words in ×. `onOpen` makes a tap on the notice open what it reports; the
/// words stay text, and Dismiss and the buttons stay buttons of their own.
public struct IosNotice: View {
    @CountsBody(IosNotice.self)
    private var countsBody

    private let title: Text
    private let subtitle: Text?
    private let tone: StatusTone
    private let look: NoticeLook
    private let primary: IosNoticeButton?
    private let secondary: IosNoticeButton?
    private let onDismiss: (() -> Void)?
    private let onOpen: (() -> Void)?

    @Environment(\.colorScheme)
    private var colorScheme

    /// The height of one line of the title, which the glyph sits in the
    /// middle of.
    @ScaledMetric(relativeTo: ThemeText.body.iOSStyle)
    private var titleLine = ThemeText.body.iOSLine

    /// The height of one line of the centred title.
    @ScaledMetric(relativeTo: ThemeText.heading.iOSStyle)
    private var centeredTitleLine = ThemeText.heading.iOSLine

    public init(
        _ title: Text,
        subtitle: Text? = nil,
        tone: StatusTone = .neutral,
        look: NoticeLook = .filled,
        primary: IosNoticeButton? = nil,
        secondary: IosNoticeButton? = nil,
        onDismiss: (() -> Void)? = nil,
        onOpen: (() -> Void)? = nil
    ) {
        self.title = title
        self.subtitle = subtitle
        self.tone = tone
        self.look = look
        self.primary = primary
        self.secondary = secondary
        self.onDismiss = onDismiss
        self.onOpen = onOpen
    }

    public var body: some View {
        Group {
            if look == .centered || look == .centeredOnStage {
                centered
            }
            else {
                openableRow
            }
        }
        .countsLayout(countsBody)
    }

    private var centered: some View {
        VStack(spacing: ThemeSpace.group) {
            HStack(alignment: .top, spacing: ThemeSpace.compact) {
                if look == .centeredOnStage, let symbol = tone.symbol {
                    Image(systemName: symbol)
                        .themeIcon(.large)
                        .fontWeight(.semibold)
                        .frame(height: centeredTitleLine)
                        .accessibilityHidden(true)
                }
                else {
                    StatusGlyph(tone, muted: true, weight: .semibold)
                        .themeIcon(.large)
                        .frame(height: centeredTitleLine)
                }
                title.themeText(.heading)
                    .foregroundStyle(centeredTitleStyle)
            }
            .foregroundStyle(look.secondaryText)
            if let subtitle {
                subtitle
                    .themeText(.body)
                    .foregroundStyle(look.secondaryText)
            }
            if primary != nil || secondary != nil {
                HStack(spacing: ThemeSpace.group) {
                    if let secondary {
                        button(secondary, kind: secondaryKind)
                    }
                    if let primary {
                        button(primary, kind: .tinted)
                    }
                }
            }
        }
        .multilineTextAlignment(.center)
        .frame(maxWidth: .infinity)
        .padding(
            .horizontal,
            look == .centeredOnStage ? 0 : ThemeSpace.section
        )
    }

    /// `button` as an `IosButton` of `kind`, which asks its confirmation
    /// from itself.
    private func button(_ button: IosNoticeButton, kind: IosButton.Kind) -> some View {
        IosButton(button.label, kind: kind, off: button.off, action: button.action)
            .confirmation(button.confirmation)
    }

    /// The centred title is the line to read over a subtitle, in the
    /// primary text colour, and grey alone.
    private var centeredTitleStyle: Color {
        if subtitle == nil { return look.secondaryText }
        return look == .centeredOnStage ? Theme.onFill : Theme.textPrimary
    }

    /// The secondary button's kind: neutral beside a primary, which has the
    /// colour.
    private var secondaryKind: IosButton.Kind {
        if primary == nil { return .plain }
        return look == .centeredOnStage ? .neutralOnStage : .neutral
    }

    /// The tone's glyph, and beside it the words with Dismiss, over the
    /// buttons.
    private var row: some View {
        HStack(alignment: .top, spacing: ThemeSpace.related) {
            if tone.symbol != nil {
                StatusGlyph(tone, weight: .semibold)
                    .themeIcon(.large)
                    .frame(height: titleLine)
            }
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                if subtitle != nil && onDismiss != nil {
                    // The sort that puts Dismiss after the subtitle holds
                    // within the title's row alone. A notice with no
                    // subtitle keeps no container of its own, so a button
                    // that holds it takes its title as the button's label.
                    lead.accessibilityElement(children: .contain)
                }
                else {
                    lead
                }
                if primary != nil || secondary != nil {
                    HStack(spacing: ThemeSpace.edge) {
                        if let secondary {
                            button(secondary, kind: secondaryKind)
                        }
                        if let primary {
                            button(primary, kind: .plain)
                        }
                    }
                    .padding(.top, ThemeSpace.compact)
                }
            }
        }
        .multilineTextAlignment(.leading)
        .padding(look == .filled ? ThemeSpace.group : 0)
        .padding(.vertical, look == .quiet ? ThemeSpace.fieldInset : 0)
        .background(
            look == .filled ? tone.noticeFill(in: colorScheme) : .clear,
            in: .rect(cornerRadius: ThemeRadius.card)
        )
    }

    /// A tap behind the row opens the notice. VoiceOver opens it through the
    /// title, which leaves the row's buttons with their own actions.
    @ViewBuilder
    private var openableRow: some View {
        if let onOpen {
            row
                .background {
                    Color.clear
                        .contentShape(.rect)
                        .onTapGesture(perform: onOpen)
                }
        }
        else {
            row
        }
    }

    /// The title with the subtitle under it, and Dismiss level with the
    /// title's top.
    private var lead: some View {
        HStack(alignment: .top, spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                openableTitle
                if let subtitle {
                    subtitle
                        .themeText(.detail)
                        .foregroundStyle(look.secondaryText)
                        // The subtitle wraps whole where the height runs
                        // short.
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if let onDismiss {
                Button(action: onDismiss) {
                    Image(systemName: "xmark")
                        .themeIcon(.small)
                        .foregroundStyle(look.secondaryText)
                        .frame(
                            width: ThemeIcon.small.size,
                            height: ThemeIcon.small.size
                        )
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text("Dismiss"))
                // VoiceOver reads the subtitle before Dismiss, as the
                // board lists them, though the button sits beside the
                // title.
                .accessibilitySortPriority(subtitle == nil ? 0 : -1)
            }
        }
    }

    @ViewBuilder
    private var openableTitle: some View {
        if let onOpen {
            title.themeText(titleText)
                .accessibilityAction(.default, onOpen)
        }
        else {
            title.themeText(titleText)
        }
    }

    /// The row's title is semibold over a subtitle, and plain alone.
    private var titleText: ThemeText {
        subtitle == nil ? .body : .strong
    }
}

extension IosNotice {
    /// Why something failed, with no fill, and Details when the error says
    /// more than its line. Details sets `details`, which the screen shows in
    /// its `failureAlert`.
    public init(failure: DisplayError, details: Binding<DisplayError?>) {
        self.init(
            Text(verbatim: failure.line),
            tone: .danger,
            look: .quiet,
            secondary: failure.detail.map { _ in
                IosNoticeButton(label: Text("Details")) { details.wrappedValue = failure }
            }
        )
    }
}
