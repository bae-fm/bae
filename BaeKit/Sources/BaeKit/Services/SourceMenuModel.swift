import Foundation

/// What one row of a field's menu shows: a source that gives a value carries
/// what choosing it does.
public enum SourceMenuLine {
    case asking
    case gives(String, choose: () -> Void)
    case nothing
    case needsKey
}

extension SourceMenuLine {
    /// What choosing the row does: nothing for a row that gives no value.
    public var choose: (() -> Void)? {
        if case .gives(_, let choose) = self {
            choose
        }
        else {
            nil
        }
    }

    /// Whether the row gives a value to choose.
    public var gives: Bool {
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
public struct SourceMenuModel {
    public struct Row {
        public let source: BridgePersonSource
        public let line: SourceMenuLine

        public init(source: BridgePersonSource, line: SourceMenuLine) {
            self.source = source
            self.line = line
        }
    }

    public let rows: [Row]
    public let unreachable: [BridgePersonSource]?

    public init(rows: [Row], unreachable: [BridgePersonSource]?) {
        self.rows = rows
        self.unreachable = unreachable
    }
}

extension SourceMenuModel {
    /// The menu of a field that takes text, a name or a bio.
    public init(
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
    public init(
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
    public init(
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
