import BaeKit
import SwiftUI

/// What pressing a `MacRow` does, which also says how it reads.
public enum MacRowPress {
    /// The row opens something: a chevron ends it.
    case opens(() -> Void)
    /// The label is a button, with the row's other controls beside it.
    case label(showsChevron: Bool, action: () -> Void)
    /// The row is itself an action that removes something.
    case removes(() -> Void)
}

private struct MacRowNote {
    let text: Text
    let tone: StatusTone?
}

private struct MacRowValue {
    let words: String
    /// Whether the words wrap beside the row's name instead of taking one
    /// line.
    let wraps: Bool

    /// Nil or empty words are no value.
    init?(_ words: String?, wraps: Bool) {
        guard let words, !words.isEmpty else { return nil }
        self.words = words
        self.wraps = wraps
    }
}

private struct MacRowOptions {
    var value: MacRowValue?
    var note: MacRowNote?
    var chip: String?
    var isStrong = false
    var isNested = false
    var press: MacRowPress?
    var selection: Bool?
}

/// A settings row, as the design system's `MacRow` draws one: a lead such as
/// a person's picture, the row's name with a note under it, then its value in
/// secondary text and its controls at the right, a group's space apart.
/// Inside a settings box the row is one line of the box.
public struct MacRow<Lead: View, Label: View, Content: View, Info: View>: View {
    @CountsBody(MacRow.self)
    private var countsBody

    private let lead: Lead
    private let label: Label
    private let content: Content
    private let info: Info
    private var options: MacRowOptions

    @Environment(\.macRowPlacement)
    private var placement
    @Environment(\.isEnabled)
    private var isEnabled

    private init(
        lead: Lead,
        label: Label,
        content: Content,
        info: Info,
        options: MacRowOptions
    ) {
        self.lead = lead
        self.label = label
        self.content = content
        self.info = info
        self.options = options
    }

    /// The row with `lead` before its name, such as a person's picture.
    public func lead<NewLead: View>(
        @ViewBuilder _ lead: () -> NewLead
    ) -> MacRow<NewLead, Label, Content, Info> where Lead == EmptyView {
        MacRow<NewLead, Label, Content, Info>(
            lead: lead(),
            label: label,
            content: content,
            info: info,
            options: options
        )
    }

    /// Places an info button beside the row's name.
    public func info<NewInfo: View>(
        @ViewBuilder _ info: () -> NewInfo
    ) -> MacRow<Lead, Label, Content, NewInfo> where Info == EmptyView {
        MacRow<Lead, Label, Content, NewInfo>(
            lead: lead,
            label: label,
            content: content,
            info: info(),
            options: options
        )
    }

    /// The row's value, in secondary text before its controls; nil or empty
    /// draws none.
    public func value(_ words: String?) -> MacRow {
        var copy = self
        copy.options.value = MacRowValue(words, wraps: false)
        return copy
    }

    /// A line under the row's name, in secondary text, or in `tone`'s colour
    /// when it says something in that tone, such as why an invite failed.
    public func note(_ text: Text?, tone: StatusTone? = nil) -> MacRow {
        var copy = self
        copy.options.note = text.map { MacRowNote(text: $0, tone: tone) }
        return copy
    }

    /// A chip after the row's name, such as a person's role.
    public func chip(_ words: String?) -> MacRow {
        var copy = self
        copy.options.chip = words
        return copy
    }

    /// The row's name in the weight of a name that heads a row, such as a
    /// person's.
    public func strong(_ on: Bool = true) -> MacRow {
        var copy = self
        copy.options.isStrong = on
        return copy
    }

    /// The row as a button that does `press`.
    public func pressing(_ press: MacRowPress?) -> MacRow {
        var copy = self
        copy.options.press = press
        return copy
    }

    /// Draws a choice row, filling it when selected.
    public func selected(_ selected: Bool) -> MacRow {
        var copy = self
        copy.options.selection = selected
        return copy
    }

    /// Joins this row to the setting above it and dims it as a whole when off.
    public func nested() -> MacRow {
        var copy = self
        copy.options.isNested = true
        return copy
    }

    @ViewBuilder
    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if options.isNested {
            rowControl
                .opacity(isEnabled ? 1 : 0.45)
                .joiningRowAboveAsRow()
        }
        else {
            rowControl
        }
    }

    /// The opacity of the value and the chevron: a row that opens or removes
    /// is one button, whose style dims the whole row while it is off.
    private var textOpacity: Double {
        switch options.press {
        case .opens?, .removes?: 1
        case .label?, nil: isEnabled || options.isNested ? 1 : ThemeOpacity.off
        }
    }

    /// The opacity of the name and its note: any pressed row has them in a
    /// button, whose style dims them while it is off.
    private var wordsOpacity: Double {
        options.press == nil ? textOpacity : 1
    }

    @ViewBuilder
    private var rowControl: some View {
        switch options.press {
        case .opens(let action)?:
            Button(action: action) { rowWithPlacement(chevron: true) }
                .buttonStyle(.accentPlain)
                .placesItselfInRow()
        case .label(let chevron, let action)?:
            displayRow(chevron: chevron, labelAction: action)
        case .removes(let action)?:
            Button(role: .destructive, action: action) {
                rowWithPlacement(chevron: false).foregroundStyle(Theme.danger)
            }
            .buttonStyle(.accentPlain)
            .placesItselfInRow()
        case nil:
            displayRow(chevron: false)
        }
    }

    /// A button and a selection fill both reach the row's edges.
    @ViewBuilder
    private func rowWithPlacement(
        chevron: Bool,
        labelAction: (() -> Void)? = nil
    ) -> some View {
        placed(row(chevron: chevron, labelAction: labelAction))
    }

    @ViewBuilder
    private func placed(_ content: some View) -> some View {
        if let placement = currentPlacement {
            content.placedInRow(placement)
                .contentShape(Rectangle())
        }
        else {
            content
        }
    }

    private var currentPlacement: MacRowPlacement? {
        placement.map { options.isNested ? $0.joiningRowAbove() : $0 }
    }

    @ViewBuilder
    private func displayRow(
        chevron: Bool,
        labelAction: (() -> Void)? = nil
    ) -> some View {
        if let selection = options.selection {
            // The fill goes inside the placement's space, so it reaches the
            // row's edges and the box adds no space of its own. The
            // container is inside the placement too, so the name's element
            // is the name's own frame and not the padded row.
            placed(
                row(chevron: chevron, labelAction: labelAction)
                    .accessibilityElement(children: .contain)
            )
            .macSelection(selection, in: Rectangle())
            .placesItselfInRow()
        }
        else {
            // VoiceOver reads the name and note before the controls at the
            // row's end, even when a control is centred between two lines.
            row(chevron: chevron, labelAction: labelAction)
                .accessibilityElement(children: .contain)
        }
    }

    private var valueWraps: Bool { options.value?.wraps == true }

    private var secondaryColor: Color {
        MacSelectionText.secondary(options.selection == true)
    }

    private func row(
        chevron: Bool,
        labelAction: (() -> Void)?
    ) -> some View {
        HStack(spacing: ThemeSpace.group) {
            lead
            LabeledContent {
                HStack(spacing: ThemeSpace.group) {
                    if let value = options.value {
                        Text(verbatim: value.words)
                            .macRowValue(
                                color: secondaryColor,
                                wraps: value.wraps
                            )
                            .opacity(textOpacity)
                    }
                    content.layoutPriority(1)
                    if chevron {
                        Image(systemName: "chevron.forward")
                            .themeIcon(.small)
                            .frame(width: 7)
                            .foregroundStyle(Theme.textSecondary)
                            .opacity(textOpacity)
                            .accessibilityHidden(true)
                    }
                }
                // A value that wraps gets the room the name leaves, where
                // the box would give each half the row.
                .layoutPriority(valueWraps ? 1 : 0)
            } label: {
                rowLabel(action: labelAction)
                    .accessibilitySortPriority(options.selection == nil ? 1 : 0)
            }
        }
        .contentShape(Rectangle())
    }

    @ViewBuilder
    private func rowLabel(action: (() -> Void)?) -> some View {
        if let action {
            Button(action: action) { rowWords.contentShape(Rectangle()) }
                .buttonStyle(.accentPlain)
        }
        else {
            rowWords
        }
    }

    /// The name and note take the room the value and controls leave, as the
    /// board's label does, so their frame (a label button's, say) fills it.
    /// Beside a value that wraps, they never get less than their own width.
    private var rowWords: some View {
        rowWordLines
            .fixedSize(horizontal: valueWraps, vertical: false)
            .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var rowWordLines: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            HStack(spacing: ThemeSpace.compact) {
                Group {
                    if options.isStrong {
                        label.themeText(.strong)
                    }
                    else {
                        label
                    }
                }
                .opacity(wordsOpacity)
                if let chip = options.chip {
                    StatusChip(verbatim: chip)
                }
                info
            }
            if let note = options.note {
                note.text
                    .themeText(.detail)
                    .foregroundStyle(
                        note.tone.map { AnyShapeStyle($0.color) }
                            ?? AnyShapeStyle(secondaryColor)
                    )
                    .opacity(wordsOpacity)
            }
        }
    }
}

extension View {
    /// The look of a `MacRow`'s value, in secondary text. The value stays
    /// whole: it takes one line, and the name and note beside it give up room
    /// and wrap, unless the value wraps. A view in a row's content draws the
    /// value this way when that view reads the value itself.
    public func macRowValue(
        color: Color = MacSelectionText.secondary(false),
        wraps: Bool = false
    ) -> some View {
        foregroundStyle(color)
            .multilineTextAlignment(.trailing)
            .lineLimit(wraps ? nil : 1)
            .fixedSize(horizontal: !wraps, vertical: wraps)
    }
}

extension MacRow where Lead == EmptyView, Info == EmptyView {
    public init(
        @ViewBuilder content: () -> Content,
        @ViewBuilder label: () -> Label
    ) {
        self.init(
            lead: EmptyView(),
            label: label(),
            content: content(),
            info: EmptyView(),
            options: MacRowOptions()
        )
    }
}

extension MacRow where Lead == EmptyView, Label == Text, Info == EmptyView {
    public init(
        _ title: LocalizedStringKey,
        @ViewBuilder content: () -> Content
    ) {
        self.init(content: content) { Text(title) }
    }

    /// A row whose right side is `value` in secondary text, then its
    /// controls.
    public init<S: StringProtocol>(
        _ title: LocalizedStringKey,
        value: S,
        @ViewBuilder content: () -> Content
    ) {
        self = MacRow(title, content: content).value(String(value))
    }
}

extension MacRow
where Lead == EmptyView, Label == Text, Content == EmptyView, Info == EmptyView
{
    /// A row whose right side is `value` in secondary text.
    public init<S: StringProtocol>(_ title: LocalizedStringKey, value: S) {
        self.init(title, value: value) {}
    }

    /// A row whose right side is `wrappingValue` in secondary text, wrapped
    /// beside the name onto as many lines as it needs, for a value of any
    /// length, such as a receiver's model.
    public init<S: StringProtocol>(
        _ title: LocalizedStringKey,
        wrappingValue: S
    ) {
        self.init(title) {}
        options.value = MacRowValue(String(wrappingValue), wraps: true)
    }
}

extension MacRow
where
    Lead == EmptyView,
    Label == Text,
    Content == ToneDotValue,
    Info == EmptyView
{
    /// A row whose right side is `value` in `tone`, after a dot of it.
    public init(
        _ title: LocalizedStringKey,
        value: String,
        tone: StatusTone
    ) {
        self.init(title) { ToneDotValue(text: value, tone: tone) }
    }
}
