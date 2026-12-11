import BaeKit
import IosComponents

extension BridgeDetailsWork {
    var row: IosDetailsRow {
        IosDetailsRow(
            lines: [IosDetailsLine(title, link: .work(id: workId))]
                + (composers?.people.map { $0.line(secondary: true) } ?? []),
            trailing: tracks?.text,
            indent: Int(depth)
        )
    }
}
