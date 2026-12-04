import BaeKit
import SwiftUI

/// Where one source's answer stands on a field's menu line.
enum SourceMenuLineState {
    case asking
    case gives(String)
    case nothing
    case needsKey
}

/// What a field's pop-up lists, as core hands it over: a row for each source
/// that can give the field, and the sources core could not reach. Each row
/// carries what choosing it does, which the editor sets from the typed menu
/// of the field.
struct SourceMenuModel {
    struct Row {
        let source: BridgePersonSource
        let state: SourceMenuLineState
        /// What choosing the row does; only a row that gives a value has one.
        let choose: (() -> Void)?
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
                switch row.state {
                case .asking:
                    Row(source: row.source, state: .asking, choose: nil)
                case .gives(let text):
                    Row(
                        source: row.source,
                        state: .gives(text),
                        choose: { pick(row.source, text) }
                    )
                case .nothing:
                    Row(source: row.source, state: .nothing, choose: nil)
                case .needsKey:
                    Row(source: row.source, state: .needsKey, choose: nil)
                }
            },
            unreachable: menu.unreachable
        )
    }

    /// The menu of the links field.
    init(
        _ menu: BridgeLinksMenu,
        pick: @escaping (BridgePersonSource, [String]) -> Void
    ) {
        self.init(
            rows: menu.rows.map { row in
                switch row.state {
                case .asking:
                    Row(source: row.source, state: .asking, choose: nil)
                case .gives(let urls):
                    Row(
                        source: row.source,
                        state: .gives(urls.joined(separator: ", ")),
                        choose: { pick(row.source, urls) }
                    )
                case .nothing:
                    Row(source: row.source, state: .nothing, choose: nil)
                case .needsKey:
                    Row(source: row.source, state: .needsKey, choose: nil)
                }
            },
            unreachable: menu.unreachable
        )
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
        return Button {
            row.choose?()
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
                detail(row.state)
            }
            .foregroundStyle(
                row.choose != nil ? Theme.textPrimary : Theme.textTertiary
            )
            .padding(.horizontal, ThemeSpace.related)
            .padding(.vertical, ThemeSpace.compact)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                isOn ? Theme.accentSoft : .clear,
                in: RoundedRectangle(cornerRadius: ThemeRadius.control)
            )
        }
        .buttonStyle(.plain)
        .disabled(row.choose == nil)
    }

    @ViewBuilder
    private func detail(_ state: SourceMenuLineState) -> some View {
        switch state {
        case .asking: MacSpinner.glyph
        case .gives(let shown):
            Text(verbatim: shown).themeText(.body).lineLimit(4)
        case .nothing: Text(none).themeText(.body)
        case .needsKey: Text("Needs a key").themeText(.body)
        }
    }
}
