import BaeKit
import SwiftUI

/// What one row of a field's menu shows: a source that gives a value carries
/// what choosing it does.
enum SourceMenuLine {
    case asking
    case gives(String, choose: () -> Void)
    case nothing
    case needsKey
}

extension SourceMenuLine {
    /// Whether the row gives a value to choose.
    var gives: Bool {
        if case .gives = self {
            true
        }
        else {
            false
        }
    }
}

/// What a field's pop-up lists, as core hands it over: a row for each source
/// that can give the field, and the sources core could not reach. The editor
/// sets what choosing a row does from the typed menu of the field.
struct SourceMenuModel {
    struct Row {
        let source: BridgePersonSource
        let line: SourceMenuLine
    }

    let rows: [Row]
    let unreachable: [BridgePersonSource]?
}

extension SourceMenuModel {
    /// The menu of a field that takes text, a name or a bio.
    init(
        _ menu: BridgeTextMenu,
        pick: @escaping (BridgePersonSource, String) -> Void
    ) {
        self.init(
            rows: menu.rows.map { row in
                Row(source: row.source, state: row.state) {
                    pick(row.source, $0)
                }
            },
            unreachable: menu.unreachable
        )
    }

    /// The menu of the links field: a row that gives addresses shows them in
    /// one line and picks them all.
    init(
        _ menu: BridgeLinksMenu,
        pick: @escaping (BridgePersonSource, [String]) -> Void
    ) {
        self.init(
            rows: menu.rows.map { row in
                switch row.state {
                case .gives(let urls):
                    // A source with no addresses has nothing to give.
                    Row(
                        source: row.source,
                        state: urls.commaJoined.map { .gives(value: $0) }
                            ?? .nothing
                    ) { _ in pick(row.source, urls) }
                case .asking:
                    Row(source: row.source, state: .asking) { _ in }
                case .nothing:
                    Row(source: row.source, state: .nothing) { _ in }
                case .needsKey:
                    Row(source: row.source, state: .needsKey) { _ in }
                }
            },
            unreachable: menu.unreachable
        )
    }
}

extension SourceMenuModel.Row {
    /// The row of a source whose answer is `state`; `choose` gets the value
    /// the row gives.
    init(
        source: BridgePersonSource,
        state: BridgeTextRowState,
        choose: @escaping (String) -> Void
    ) {
        self.source = source
        line =
            switch state {
            case .asking: .asking
            case .gives(let value): .gives(value, choose: { choose(value) })
            case .nothing: .nothing
            case .needsKey: .needsKey
            }
    }
}

/// The menu a field's pop-up opens: a row for each source with its value
/// under its name, a source with nothing for the field or that needs a key
/// dimmed, and one line that names the sources core could not reach.
struct SourceMenuView: View {
    /// The menu core answers; `nil` until it delivers.
    let menu: SourceMenuModel?
    /// The line that names the sources core could not reach.
    let offline: (String) -> String
    /// The source the field's value came from, checked.
    let checked: BridgePersonSource?
    /// What a dimmed line says for a source that has nothing for the field.
    let none: LocalizedStringKey
    /// Called once a row's choice is made.
    let onChosen: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            if let menu {
                ForEach(menu.rows, id: \.source) { row in
                    line(row)
                }
                if let unreachable = menu.unreachable {
                    Text(verbatim: offline(unreachable.named()))
                        .themeText(.body)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            else {
                MacSpinner.glyph
            }
        }
        .padding(ThemeSpace.compact)
        .frame(maxWidth: 360, alignment: .leading)
    }

    private func line(_ row: SourceMenuModel.Row) -> some View {
        let isOn = row.source == checked
        let gives = row.line.gives
        return Button {
            if case .gives(_, let choose) = row.line {
                choose()
            }
            onChosen()
        } label: {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(verbatim: row.source.name)
                    .themeText(.rowTitle)
                    .overlay(alignment: .leading) {
                        // The check hangs in the margin, so the names share
                        // one left edge.
                        Image(systemName: "checkmark")
                            .themeIcon(.small)
                            .opacity(isOn ? 1 : 0)
                            .alignmentGuide(.leading) {
                                $0[.trailing] + ThemeSpace.inline
                            }
                    }
                detail(row.line)
            }
            .foregroundStyle(gives ? Theme.textPrimary : Theme.textTertiary)
            .padding(.horizontal, ThemeSpace.related)
            .padding(.vertical, ThemeSpace.compact)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                isOn ? Theme.accentSoft : .clear,
                in: RoundedRectangle(cornerRadius: ThemeRadius.control)
            )
        }
        .buttonStyle(.plain)
        .disabled(!gives)
    }

    @ViewBuilder
    private func detail(_ line: SourceMenuLine) -> some View {
        switch line {
        case .asking: MacSpinner.glyph
        case .gives(let shown, _):
            Text(verbatim: shown).themeText(.body).lineLimit(4)
        case .nothing: Text(none).themeText(.body)
        case .needsKey: Text("Needs a key").themeText(.body)
        }
    }
}
