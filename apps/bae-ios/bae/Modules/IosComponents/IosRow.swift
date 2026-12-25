import BaeKit
import BaeKitViews
import PhotosUI
import SwiftUI

/// The colour of an `IosRow`'s title.
public enum IosRowLook {
    case plain
    /// A row that does something: the title in the accent.
    case action
    /// A row that removes or discards: the title in red.
    case destructive
}

/// What a tap anywhere on an `IosRow` does.
public enum IosRowPress {
    /// Opens a screen: a chevron ends the row.
    case opens(() -> Void)
    /// Runs something, with no chevron, as an action row or a library on the
    /// welcome screen.
    case runs(() -> Void)
    /// Chooses the row from a list of choices: the chosen row ends in a
    /// checkmark in the accent.
    case chooses(isChosen: Bool, () -> Void)
    /// Opens the system's photo picker, which sets `selection` to the image
    /// the person picks: no chevron ends the row.
    case picksPhoto(selection: Binding<PhotosPickerItem?>)
}

/// What leads an `IosRow`, before its text.
public enum IosRowLead {
    /// An SF Symbol, in the accent.
    case symbol(String)
    /// A person's picture: the version of their avatar, or their initials
    /// while they have none.
    case avatar(initials: String, picture: (person: String, version: String)?)
}

/// One row of an `IosList`: the `title`, a `subtitle` under it, a `value` at
/// its end in secondary text, and a control such as an `IosSwitch` at the end
/// (`trailing`). `look` draws the title in the accent, as a row that does
/// something, or in red. `tone` colours the subtitle, or the value when there
/// is no subtitle, in a status's colour. `lead` leads the row with an SF
/// Symbol in the accent, or a person's picture or initials. `tag` puts a status chip after
/// the title. `press` says what a tap does: open a screen, with a chevron at
/// the end; run something; or choose the row from a list of choices, with a
/// checkmark on the chosen one. `off` dims the row while it can't be used.
/// A `value` takes one line; `wrappingValue` wraps beside the title onto as
/// many lines as it needs, for a value of any length, such as a receiver's
/// model.
/// The trailing control stays apart from the row's press and words, so a
/// tap and VoiceOver reach it on its own.
public struct IosRow<Trailing: View>: View {
    @CountsBody(IosRow.self)
    private var countsBody

    public typealias Look = IosRowLook
    public typealias Press = IosRowPress
    public typealias Lead = IosRowLead

    /// Whether the photo picker of a `picksPhoto` row is up.
    @State
    private var isPickingPhoto = false

    private struct Value {
        let text: Text
        /// Whether the text wraps beside the title instead of taking one line.
        let wraps: Bool
    }

    private let title: Text
    private let subtitle: Text?
    private var value: Value?
    private let tone: StatusTone?
    private let look: Look
    private let lead: Lead?
    private let tag: Text?
    private let press: Press?
    private let isOff: Bool
    private let trailing: Trailing

    public init(
        _ title: Text,
        subtitle: Text? = nil,
        value: Text? = nil,
        tone: StatusTone? = nil,
        look: Look = .plain,
        lead: Lead? = nil,
        tag: Text? = nil,
        press: Press? = nil,
        off: Bool = false,
        @ViewBuilder trailing: () -> Trailing
    ) {
        self.title = title
        self.subtitle = subtitle
        self.value = value.map { Value(text: $0, wraps: false) }
        self.tone = tone
        self.look = look
        self.lead = lead
        self.tag = tag
        self.press = press
        self.isOff = off
        self.trailing = trailing()
    }

    public var body: some View {
        HStack(spacing: 0) {
            pressable
                // The row's words are read before its end control, whose
                // frame can start higher than the words' lines.
                .accessibilitySortPriority(1)
            if hasTrailing {
                trailing
                    .environment(\.endsRow, true)
                    .padding(.vertical, ThemeSpace.fieldInset)
                    .padding(.trailing, ThemeSpace.edge)
            }
        }
        .accessibilityElement(children: .contain)
        .disabled(isOff)
        .opacity(isOff ? ThemeOpacity.off : 1)
        .countsLayout(countsBody)
    }

    /// Whether the row ends in a control of its own, such as a switch or a
    /// More menu, which stays outside the row's press and its words, so that
    /// a tap and VoiceOver reach it apart from the row.
    private var hasTrailing: Bool { Trailing.self != EmptyView.self }

    @ViewBuilder
    private var pressable: some View {
        switch press {
        case nil:
            content
        case .opens(let action), .runs(let action):
            Button(action: action) { content }
                .buttonStyle(IosRowPressStyle())
        case .chooses(let isChosen, let action):
            Button(action: action) { content }
                .buttonStyle(IosRowPressStyle())
                .accessibilityAddTraits(isChosen ? .isSelected : [])
        case .picksPhoto(let selection):
            // Not a `PhotosPicker`, whose label closure is sendable and so
            // can't capture the content of a row that is generic over its
            // end control.
            Button {
                isPickingPhoto = true
            } label: {
                content
            }
            .buttonStyle(IosRowPressStyle())
            .photosPicker(isPresented: $isPickingPhoto, selection: selection, matching: .images)
        }
    }

    private var content: some View {
        HStack(spacing: ThemeSpace.group) {
            if let lead {
                LeadView(lead: lead)
            }
            if let value {
                ValueBesideWords(wrapsValue: value.wraps) {
                    words
                    value.text
                        .themeText(.body)
                        .lineLimit(value.wraps ? nil : 1)
                        .multilineTextAlignment(.trailing)
                        .foregroundStyle(
                            subtitle == nil
                                ? tone?.color ?? Theme.textSecondary
                                : Theme.textSecondary
                        )
                }
            }
            else {
                words
            }
            end
        }
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.leading, ThemeSpace.edge)
        .padding(.trailing, hasTrailing ? ThemeSpace.group : ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        // The row is its whole box, to a finger and to VoiceOver, as the
        // board's is.
        .contentShape([.interaction, .accessibility], .rect)
    }

    /// The title, with its tag, over the subtitle.
    private var words: some View {
        lines
            .multilineTextAlignment(.leading)
            .frame(maxWidth: .infinity, alignment: .leading)
    }

    /// The title and the subtitle. In a row that ends in a control of its
    /// own and runs nothing, they are one container whose sort priority
    /// puts both before the end control, each read as its own text, as the
    /// board lists them, and whose frame is the words' own.
    @ViewBuilder
    private var lines: some View {
        if case .none = press, hasTrailing {
            stackedLines
                .accessibilityElement(children: .contain)
                .accessibilitySortPriority(1)
        }
        else {
            stackedLines
        }
    }

    private var stackedLines: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: ThemeSpace.related) {
                title
                    .themeText(.body)
                    .foregroundStyle(titleColor)
                if let tag {
                    StatusChip(tag)
                }
            }
            if let subtitle {
                subtitle
                    .themeText(.detail)
                    .foregroundStyle(tone?.color ?? Theme.textSecondary)
            }
        }
    }

    /// The checkmark of a chosen row, or the chevron of a row that opens a
    /// screen.
    @ViewBuilder
    private var end: some View {
        switch press {
        case .opens:
            IosChevron()
        case .chooses(let isChosen, _):
            Image(systemName: "checkmark")
                .themeIcon(.medium)
                .foregroundStyle(Theme.accent)
                .opacity(isChosen ? 1 : 0)
                .accessibilityHidden(true)
        case .runs, .picksPhoto, nil:
            EmptyView()
        }
    }

    private var titleColor: Color {
        switch look {
        case .plain: Theme.textPrimary
        case .action: Theme.accent
        case .destructive: Theme.danger
        }
    }
}

extension IosRow where Trailing == EmptyView {
    public init(
        _ title: Text,
        subtitle: Text? = nil,
        value: Text? = nil,
        tone: StatusTone? = nil,
        look: Look = .plain,
        lead: Lead? = nil,
        tag: Text? = nil,
        press: Press? = nil,
        off: Bool = false
    ) {
        self.init(
            title,
            subtitle: subtitle,
            value: value,
            tone: tone,
            look: look,
            lead: lead,
            tag: tag,
            press: press,
            off: off
        ) {
            EmptyView()
        }
    }

    /// A row whose value wraps beside the title.
    public init(_ title: Text, wrappingValue: Text) {
        self.init(title)
        value = Value(text: wrappingValue, wraps: true)
    }
}

/// A row's words, then its value, as the boards set them: the value takes
/// its own width, up to `valueShare` of the space, and the words take the
/// rest. A value that wraps takes up to the space the words leave at their
/// own width. An `HStack` instead offers each half, which cuts a value off
/// while the words leave room for it.
private struct ValueBesideWords: Layout {
    private static let valueShare = 0.55

    let wrapsValue: Bool

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache _: inout Void
    ) -> CGSize {
        let width =
            proposal.width
            ?? subviews.reduce(ThemeSpace.group) { $0 + $1.sizeThatFits(.unspecified).width }
        let value = valueSize(subviews, in: width)
        let words = subviews[0].sizeThatFits(wordsProposal(width: width, value: value))
        return CGSize(width: width, height: max(words.height, value.height))
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal _: ProposedViewSize,
        subviews: Subviews,
        cache _: inout Void
    ) {
        let value = valueSize(subviews, in: bounds.width)
        subviews[0]
            .place(
                at: CGPoint(x: bounds.minX, y: bounds.midY),
                anchor: .leading,
                proposal: wordsProposal(width: bounds.width, value: value)
            )
        subviews[1]
            .place(
                at: CGPoint(x: bounds.maxX, y: bounds.midY),
                anchor: .trailing,
                proposal: ProposedViewSize(value)
            )
    }

    private func valueSize(_ subviews: Subviews, in width: CGFloat) -> CGSize {
        let ideal = subviews[1].sizeThatFits(.unspecified).width
        let room =
            wrapsValue
            ? max(0, width - ThemeSpace.group - subviews[0].sizeThatFits(.unspecified).width)
            : width * Self.valueShare
        return subviews[1]
            .sizeThatFits(
                ProposedViewSize(width: min(ideal, room), height: nil)
            )
    }

    private func wordsProposal(width: CGFloat, value: CGSize) -> ProposedViewSize {
        ProposedViewSize(width: max(0, width - value.width - ThemeSpace.group), height: nil)
    }
}

/// The symbol or the person's picture that leads a row.
private struct LeadView: View {
    @CountsBody(LeadView.self)
    private var countsBody

    let lead: IosRowLead

    var body: some View {
        Group {
            switch lead {
            case .symbol(let name):
                Image(systemName: name)
                    .themeIcon(.medium)
                    .foregroundStyle(Theme.accent)
                    .frame(width: ThemeSize.lead)
                    .accessibilityHidden(true)
            case .avatar(let initials, let picture):
                Avatar(initials: initials, picture: picture, size: ThemeSize.rowArtwork)
            }
        }
        .countsLayout(countsBody)
    }
}

/// A row's press: the pressed fill under the whole row while a finger is
/// on it.
struct IosRowPressStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background(configuration.isPressed ? Theme.pressed : .clear)
    }
}
