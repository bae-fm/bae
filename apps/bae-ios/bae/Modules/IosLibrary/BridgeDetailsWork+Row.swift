import BaeKit
import IosComponents
import IosServices

extension BridgeDetailsWork {
    var row: IosDetailsRow {
        IosDetailsRow(
            lines: [IosDetailsLine(title, link: page.route)]
                + (composers?.people.map { $0.line(secondary: true) } ?? []),
            trailing: tracks?.text,
            indent: Int(depth)
        )
    }
}
