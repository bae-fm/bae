import BaeKit
import SwiftUI

extension BridgePersonSource {
    /// The source's name on a menu line.
    var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        }
    }
}

extension BridgeFetchedSource {
    /// The source's name on a pictures section's heading.
    var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        case .commons: String(localized: "Wikimedia Commons")
        }
    }
}

extension BridgeFieldValue {
    /// What a menu line shows of the value a source gives.
    var shown: String {
        switch self {
        case .text(let text): text
        case .links(let urls): urls.joined(separator: ", ")
        }
    }
}

extension [BridgePersonSource] {
    /// The sources named in one phrase, joined by "or".
    var named: String {
        map(\.name).formatted(.list(type: .or))
    }
}

/// The menu a field's pop-up opens, as core hands it over: a row for each
/// source that can give the field with its value under its name, a source
/// with nothing for the field or that needs a key dimmed, and one line that
/// names the sources core could not reach.
struct SourceMenuView: View {
    /// The menu core answers; `nil` until it delivers.
    let menu: BridgeFieldMenu?
    /// The line that names the sources core could not reach.
    let offline: (String) -> String
    /// The source the field's value came from, checked.
    let checked: BridgePersonSource?
    /// What a dimmed line says for a source that has nothing for the field.
    let none: LocalizedStringKey
    let onPick: (BridgeMenuRow, BridgeFieldValue) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            if let menu {
                ForEach(menu.rows, id: \.source) { row in
                    line(row)
                }
                if !menu.unreachable.isEmpty {
                    Text(verbatim: offline(menu.unreachable.named))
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

    private func line(_ row: BridgeMenuRow) -> some View {
        let isOn = row.source == checked
        return Button {
            if case .gives(let value) = row.state { onPick(row, value) }
        } label: {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(verbatim: (isOn ? "✓ " : "") + row.source.name)
                    .themeText(.rowTitle)
                detail(row.state)
            }
            .foregroundStyle(
                row.state.givesValue ? Theme.textPrimary : Theme.textTertiary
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
        .disabled(!row.state.givesValue)
    }

    @ViewBuilder
    private func detail(_ state: BridgeMenuRowState) -> some View {
        switch state {
        case .asking: MacSpinner.glyph
        case .gives(let value):
            Text(verbatim: value.shown).themeText(.body).lineLimit(4)
        case .nothing: Text(none).themeText(.body)
        case .needsKey: Text("Needs a key").themeText(.body)
        }
    }
}

extension BridgeMenuRowState {
    /// Whether the row offers a value to pick.
    var givesValue: Bool {
        if case .gives = self {
            true
        }
        else {
            false
        }
    }
}
