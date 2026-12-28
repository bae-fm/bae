import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// One field of a person's editor: its label with a pop-up at its end that
/// names the source the value came from, then the value as text the person
/// can't type into. Opening the pop-up (`menu`) asks every linked source for
/// its value as it is now: a source that has not answered shows a spinner, a
/// source with nothing for the field is dimmed with `none`, one line says
/// that a busy MusicBrainz keeps the sources asking, and when core could not
/// reach sources one line says so (`offline`). While a source shows
/// a value from Discogs, Discogs' data notice ends the pop-up. Picking a source
/// fills the field with its value. The pop-up of a person who links no record
/// is one line that says so.
public struct IosSourceField: View {
    @CountsBody(IosSourceField.self)
    private var countsBody

    let label: Text
    let value: String
    /// The source the value came from, when it is known: the pop-up names it
    /// and the menu checks it.
    let source: BridgePersonSource?
    /// What the open pop-up lists; `nil` while core has not answered. The
    /// field calls it only while the pop-up is open.
    let menu: () -> SourceMenuAnswer?
    /// What a source with nothing for the field says in the menu.
    let none: String
    /// The line that names the sources core could not reach.
    let offline: (String) -> String
    @Binding
    var isOpen: Bool

    public init(
        label: Text,
        value: String,
        source: BridgePersonSource?,
        menu: @escaping () -> SourceMenuAnswer?,
        none: String,
        offline: @escaping (String) -> String,
        isOpen: Binding<Bool>
    ) {
        self.label = label
        self.value = value
        self.source = source
        self.menu = menu
        self.none = none
        self.offline = offline
        _isOpen = isOpen
    }

    @Environment(\.accentChoice)
    private var accent

    /// How far under the field's top the pop-up opens, which clears its
    /// label line.
    private static var menuTop: CGFloat { 24 }
    /// The pop-up's widest, its padding included.
    private static var menuMaxWidth: CGFloat { 300 }
    private static var menuShadowBlur: CGFloat { 28 }
    private static var menuShadowOffset: CGFloat { 8 }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            HStack(alignment: .firstTextBaseline) {
                label
                Spacer(minLength: ThemeSpace.group)
                Button {
                    isOpen = !isOpen
                } label: {
                    HStack(spacing: ThemeSpace.compact) {
                        Text(verbatim: source?.name ?? String(localized: "Source"))
                        Image(systemName: "chevron.down")
                            .themeIcon(.small)
                            .accessibilityHidden(true)
                    }
                    .foregroundStyle(Theme.accent)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text("Source"))
                .accessibilityValue(Text(verbatim: source?.name ?? ""))
            }
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            Text(verbatim: value)
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
                .multilineTextAlignment(.leading)
                // The value wraps whole where the height runs short.
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .textSelection(.enabled)
        }
        .overlay(alignment: .topTrailing) {
            if isOpen {
                popUp
                    .offset(y: Self.menuTop)
                    // VoiceOver reads the pop-up after the value it covers,
                    // each line of it as its own element.
                    .accessibilityElement(children: .contain)
                    .accessibilitySortPriority(-1)
            }
        }
        .accessibilityElement(children: .contain)
        .zIndex(isOpen ? 1 : 0)
        .countsLayout(countsBody)
    }

    private var popUp: some View {
        let answer = menu()
        return ContentWidth(maximum: Self.menuMaxWidth) {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                switch answer {
                case nil:
                    IosSpinner()
                        .padding(ThemeSpace.related)
                case .noLinkedRecord:
                    note(SourceMenuAnswer.noLinkedRecordLine)
                case .sources(let model):
                    sourceLines(model)
                }
            }
            .padding(ThemeSpace.compact)
        }
        .background {
            ShadowedFace(
                cornerRadius: ThemeRadius.card,
                blur: Self.menuShadowBlur,
                offset: Self.menuShadowOffset
            )
        }
    }

    /// The sources' rows, the lines under them and Discogs' data notice.
    @ViewBuilder
    private func sourceLines(_ model: SourceMenuModel) -> some View {
        ForEach(Array(model.rows.enumerated()), id: \.offset) { _, row in
            rowView(row)
        }
        if model.musicBrainzBusy {
            note(.musicBrainzBusy)
        }
        if let unreachable = model.unreachable {
            note(offline(unreachable.map(\.name).sentenceLine))
        }
        if let discogsPage = model.discogsPage {
            IosDiscogsDataNotice(
                page: discogsPage,
                inset: ThemeSpace.related
            )
            .padding(.bottom, ThemeSpace.compact)
        }
    }

    /// A line under the sources' rows, or in their place.
    private func note(_ words: String) -> some View {
        Text(verbatim: words)
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .padding(ThemeSpace.related)
    }

    @ViewBuilder
    private func rowView(_ row: SourceMenuModel.Row) -> some View {
        let isChosen = row.source == source && row.line.gives
        let content = VStack(alignment: .leading, spacing: ThemeSpace.line) {
            Text(verbatim: (isChosen ? "✓ " : "") + row.source.name)
                .themeText(.heading)
            switch row.line {
            case .asking:
                IosSpinner()
                    .padding(.vertical, ThemeSpace.inline)
            case .gives(let value, _):
                Text(verbatim: value)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .fixedSize(horizontal: false, vertical: true)
            case .nothing:
                Text(verbatim: none)
                    .themeText(.detail)
            case .needsKey:
                Text("Needs a key")
                    .themeText(.detail)
            }
        }
        .foregroundStyle(
            row.line.gives || row.line.isAsking ? Theme.textPrimary : Theme.textTertiary
        )
        .padding(.horizontal, ThemeSpace.related)
        .padding(.vertical, ThemeSpace.compact)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            isChosen ? accent.buttonColor : .clear,
            in: .rect(cornerRadius: ThemeRadius.control)
        )
        .contentShape(.rect)
        if case .gives(_, let choose) = row.line {
            Button(action: choose) { content }
                .buttonStyle(.plain)
        }
        else {
            content
        }
    }
}

extension [String] {
    /// The names as one phrase with the language's "or", for a sentence that
    /// says which sources failed.
    fileprivate var sentenceLine: String {
        formatted(.list(type: .or))
    }
}

/// Its one subview as wide as the subview's own width, at most `maximum`,
/// wrapping within it: a pop-up fits its rows and stops at its widest.
private struct ContentWidth: Layout {
    let maximum: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout Void)
        -> CGSize
    {
        subviews[0].sizeThatFits(ProposedViewSize(width: width(subviews[0], proposal), height: nil))
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal _: ProposedViewSize,
        subviews: Subviews,
        cache _: inout Void
    ) {
        subviews[0]
            .place(
                at: bounds.origin,
                proposal: ProposedViewSize(width: bounds.width, height: nil)
            )
    }

    private func width(_ subview: LayoutSubview, _ proposal: ProposedViewSize) -> CGFloat {
        min(subview.sizeThatFits(.unspecified).width, maximum, proposal.width ?? .infinity)
    }
}
