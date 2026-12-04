import BaeKit
import SwiftUI

/// What a field's pop-up lists, as core hands it over: a row for each source
/// that can give the field, and the sources core could not reach.
struct IosSourceMenu {
    /// What one source answered for the field.
    enum Line {
        /// The source has not answered yet.
        case asking
        /// The source gives `value`, which `choose` puts in the field.
        case gives(String, choose: () -> Void)
        /// The source has nothing for the field.
        case nothing
        /// The source needs a key the person has not entered.
        case needsKey
    }

    struct Row {
        let source: BridgePersonSource
        let line: Line
    }

    let rows: [Row]
    /// The sources core could not reach, when it could not reach some.
    let unreachable: [BridgePersonSource]?
}

/// One field of a person's editor: its label with a pop-up at its end that
/// names the source the value came from, then the value as text the person
/// can't type into. Opening the pop-up (`menu`) asks every linked source for
/// its value as it is now: a source that has not answered shows a spinner, a
/// source with nothing for the field is dimmed with `none`, and when core
/// could not reach sources one line says so (`offline`). Picking a source
/// fills the field with its value.
struct IosSourceField: View {
    let label: Text
    let value: String
    /// The source the value came from, when it is known: the pop-up names it
    /// and the menu checks it.
    let source: BridgePersonSource?
    /// What the open pop-up lists; `nil` while core has not answered. The
    /// field calls it only while the pop-up is open.
    let menu: () -> IosSourceMenu?
    /// What a source with nothing for the field says in the menu.
    let none: String
    /// The line that names the sources core could not reach.
    let offline: (String) -> String
    @Binding
    var isOpen: Bool

    @Environment(\.accentChoice)
    private var accent

    /// How far under the field's top the pop-up opens, which clears its
    /// label line.
    private static var menuTop: CGFloat { 24 }
    private static var menuMaxWidth: CGFloat { 300 }
    private static var menuShadowBlur: CGFloat { 28 }
    private static var menuShadowOffset: CGFloat { 8 }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            HStack(alignment: .firstTextBaseline) {
                label
                Spacer(minLength: ThemeSpace.group)
                Button {
                    isOpen.toggle()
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
                .foregroundStyle(Theme.textPrimary)
                .frame(maxWidth: .infinity, alignment: .leading)
                .textSelection(.enabled)
        }
        .overlay(alignment: .topTrailing) {
            if isOpen {
                popUp
                    .offset(y: Self.menuTop)
            }
        }
        .zIndex(isOpen ? 1 : 0)
    }

    private var popUp: some View {
        let model = menu()
        return VStack(alignment: .leading, spacing: ThemeSpace.line) {
            if let model {
                ForEach(Array(model.rows.enumerated()), id: \.offset) { _, row in
                    rowView(row)
                }
                if let unreachable = model.unreachable, !unreachable.isEmpty {
                    Text(verbatim: offline(unreachable.map(\.name).sentenceLine))
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                        .padding(.vertical, ThemeSpace.related)
                        .padding(.horizontal, ThemeSpace.fieldInset)
                }
            }
            else {
                IosSpinner()
                    .padding(ThemeSpace.related)
            }
        }
        .frame(maxWidth: Self.menuMaxWidth, alignment: .leading)
        .padding(ThemeSpace.compact)
        .background(
            Theme.surfaceElevated,
            in: .rect(cornerRadius: ThemeRadius.card)
        )
        .shadow(
            color: Theme.shadow,
            radius: Self.menuShadowBlur / 2,
            y: Self.menuShadowOffset
        )
    }

    @ViewBuilder
    private func rowView(_ row: IosSourceMenu.Row) -> some View {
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
                Text("Needs a Discogs key")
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

extension IosSourceMenu.Line {
    fileprivate var gives: Bool {
        if case .gives = self {
            true
        }
        else {
            false
        }
    }

    fileprivate var isAsking: Bool {
        if case .asking = self {
            true
        }
        else {
            false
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
