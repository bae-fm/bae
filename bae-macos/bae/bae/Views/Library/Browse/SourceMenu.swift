import BaeKit
import SwiftUI

/// What a person editor field's source menu lists: each source asked, with
/// what it says for the field, or one line that the sources can't be reached.
enum SourceMenu: Equatable {
    case choices([SourceChoice])
    case offline(String)

    /// What the menu of a field lists, from the answers of the sources.
    /// `value` reads what a source says for the field, or `nil` when it has
    /// nothing. The menu is the offline line when every source asked is
    /// unreachable.
    static func make(
        _ entries: [BridgeSourceEntry],
        value: (BridgeSourceValues) -> String?
    ) -> SourceMenu {
        let asked = entries.filter { $0.source != .commons }
        let unreachable = asked.filter { $0.state == .unreachable }
        if !asked.isEmpty, unreachable.count == asked.count {
            let names = ListFormatter.localizedString(
                byJoining: asked.map { $0.source.name }
            )
            return .offline(
                String(
                    localized:
                        "bae cannot reach \(names) offline, so the field stays as it is."
                )
            )
        }
        return .choices(
            asked.map { entry in
                SourceChoice(
                    source: entry.source,
                    state: SourceChoice.State(entry.state, value: value)
                )
            }
        )
    }
}

/// One source in a field's menu.
struct SourceChoice: Identifiable, Equatable {
    enum State: Equatable {
        case asking
        case value(String)
        case none
        case needsKey
        case unreachable

        init(
            _ state: BridgeSourceState,
            value: (BridgeSourceValues) -> String?
        ) {
            switch state {
            case .asking: self = .asking
            case .needsKey: self = .needsKey
            case .unreachable: self = .unreachable
            case .answered(let values):
                self = value(values).map { .value($0) } ?? .none
            }
        }
    }

    let source: BridgeFetchedSource
    let state: State
    var id: BridgeFetchedSource { source }
}

extension BridgeFetchedSource {
    /// The source's name on a menu line.
    var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        case .commons: String(localized: "Wikimedia Commons")
        }
    }

    /// The source a pick from this one records, when it gives names, bios
    /// and links.
    var personSource: BridgePersonSource? {
        switch self {
        case .musicBrainz: .musicBrainz
        case .discogs: .discogs
        case .wikipedia: .wikipedia
        case .commons: nil
        }
    }
}

/// The menu a field's pop-up opens: a line for each source, with its value
/// under its name; a source with nothing for the field, or that can't be
/// asked, shows dimmed.
struct SourceMenuView: View {
    let menu: SourceMenu?
    /// The source the field's value came from, checked.
    let checked: BridgeFetchedSource?
    /// What a dimmed line says for a source that has nothing for the field.
    let none: LocalizedStringKey
    let onPick: (BridgeFetchedSource) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            switch menu {
            case .none:
                MacSpinner.glyph
            case .offline(let words):
                Text(verbatim: words)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            case .choices(let choices):
                ForEach(choices) { choice in
                    line(choice)
                }
            }
        }
        .padding(ThemeSpace.compact)
        .frame(maxWidth: 360, alignment: .leading)
    }

    private func line(_ choice: SourceChoice) -> some View {
        let isOn = choice.source == checked
        return Button {
            onPick(choice.source)
        } label: {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(verbatim: (isOn ? "✓ " : "") + choice.source.name)
                    .themeText(.rowTitle)
                detail(choice.state)
            }
            .foregroundStyle(
                choice.state.isDimmed ? Theme.textTertiary : Theme.textPrimary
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
        .disabled(!choice.state.isPickable)
    }

    @ViewBuilder
    private func detail(_ state: SourceChoice.State) -> some View {
        switch state {
        case .asking: MacSpinner.glyph
        case .value(let text):
            Text(verbatim: text).themeText(.body).lineLimit(4)
        case .none: Text(none).themeText(.body)
        case .needsKey: Text("Needs a key").themeText(.body)
        case .unreachable: Text("Cannot be reached").themeText(.body)
        }
    }
}

extension SourceChoice.State {
    var isPickable: Bool {
        if case .value = self {
            true
        }
        else {
            false
        }
    }

    var isDimmed: Bool {
        switch self {
        case .none, .needsKey, .unreachable: true
        case .asking, .value: false
        }
    }
}

extension BridgePersonSource {
    /// The source a menu checks for a bio that came from this one.
    var fetched: BridgeFetchedSource {
        switch self {
        case .wikipedia: .wikipedia
        case .discogs: .discogs
        case .musicBrainz: .musicBrainz
        }
    }
}
