import BaeKit

extension BridgeDetailsCredit {
    var row: IosDetailsRow {
        .entry(
            lines: people.map(\.line) + [IosDetailsLine(role.text, secondary: true)],
            trailing: tracks?.text,
            indent: 0
        )
    }
}
