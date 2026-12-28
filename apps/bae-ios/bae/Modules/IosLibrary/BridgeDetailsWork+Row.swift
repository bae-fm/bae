import BaeKit
import IosComponents
import IosServices

extension BridgeDetailsWork {
    /// The page the work's title opens. The iPhone has pages for the works the library
    /// holds, so the title of one it lacks opens nothing.
    var route: LibraryRoute? {
        switch page {
        case .held(let workId): .work(id: workId)
        case .lacked: nil
        }
    }

    var row: IosDetailsRow {
        IosDetailsRow(
            lines: [IosDetailsLine(title, link: route)]
                + (composers?.people.map { $0.line(secondary: true) } ?? []),
            trailing: tracks?.text,
            indent: Int(depth)
        )
    }
}
