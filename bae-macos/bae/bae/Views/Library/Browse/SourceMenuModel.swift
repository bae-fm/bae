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
    /// What choosing the row does: nothing for a row that gives no value.
    fileprivate var choose: (() -> Void)? {
        if case .gives(_, let choose) = self {
            choose
        }
        else {
            nil
        }
    }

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
                    Row(
                        source: row.source,
                        state: .gives(value: urls.commaLine)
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

extension SourceMenuModel {
    /// What the pop-up of a field lists: a row for each source with its value
    /// under its name, a source with nothing for the field or that needs a
    /// key dimmed, one line that names the sources core could not reach, and
    /// a spinner until core has answered (`model` is `nil`).
    static func popUpEntries(
        _ model: SourceMenuModel?,
        offline: (String) -> String,
        none: String
    ) -> [MacPopUpEntry<BridgePersonSource?>] {
        guard let model else { return [.waiting] }
        var entries = model.rows.map { row in
            MacPopUpEntry.option(
                MacPopUpOption(
                    verbatim: row.source.name,
                    value: Optional(row.source),
                    disabled: !row.line.gives,
                    detail: row.line.detail(none: none),
                    choose: row.line.choose
                )
            )
        }
        if let unreachable = model.unreachable {
            entries.append(.note(offline(unreachable.named())))
        }
        return entries
    }
}

extension SourceMenuLine {
    /// The line under the source's name in the menu.
    fileprivate func detail(none: String) -> MacMenuDetail {
        switch self {
        case .asking: .spinner
        case .gives(let shown, _): .text(shown)
        case .nothing: .text(none)
        case .needsKey: .text(String(localized: "Needs a key"))
        }
    }
}
