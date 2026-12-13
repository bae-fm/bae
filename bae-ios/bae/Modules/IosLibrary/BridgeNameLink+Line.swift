import BaeKit
import IosComponents

extension BridgeNameLink {
    var line: IosDetailsLine {
        line(secondary: false)
    }

    func line(secondary: Bool) -> IosDetailsLine {
        IosDetailsLine(name, link: link?.route, secondary: secondary)
    }
}
