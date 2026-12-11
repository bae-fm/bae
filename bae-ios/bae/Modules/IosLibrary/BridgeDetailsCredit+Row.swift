import BaeKit
import IosComponents

extension BridgeDetailsCredit {
    var row: IosDetailsRow {
        IosDetailsRow(
            lines: people.map(\.line) + [IosDetailsLine(role.text, secondary: true)],
            trailing: tracks?.text,
            indent: 0
        )
    }
}
