import BaeKit

extension IosSourceMenu {
    /// The menu of a field that takes text, a name or a bio: choosing a row
    /// hands its source and value to `pick`.
    init(_ menu: BridgeTextMenu, pick: @escaping (BridgePersonSource, String) -> Void) {
        self.init(
            rows: menu.rows.map { row in
                Row(source: row.source, line: Line(row.state) { pick(row.source, $0) })
            },
            unreachable: menu.unreachable
        )
    }

    /// The menu of the links field: a row that gives addresses shows them in
    /// one line and picks them all.
    init(_ menu: BridgeLinksMenu, pick: @escaping (BridgePersonSource, [String]) -> Void) {
        self.init(
            rows: menu.rows.map { row in
                switch row.state {
                case .gives(let urls):
                    Row(
                        source: row.source,
                        line: .gives(urls.commaLine, choose: { pick(row.source, urls) })
                    )
                case .asking: Row(source: row.source, line: .asking)
                case .nothing: Row(source: row.source, line: .nothing)
                case .needsKey: Row(source: row.source, line: .needsKey)
                }
            },
            unreachable: menu.unreachable
        )
    }
}

extension IosSourceMenu.Line {
    /// The line of a source whose answer is `state`; `choose` gets the value
    /// the line gives.
    fileprivate init(_ state: BridgeTextRowState, choose: @escaping (String) -> Void) {
        self =
            switch state {
            case .asking: .asking
            case .gives(let value): .gives(value, choose: { choose(value) })
            case .nothing: .nothing
            case .needsKey: .needsKey
            }
    }
}
