import BaeKit

extension BridgeNameLink {
    var line: IosDetailsLine {
        line(secondary: false)
    }

    func line(secondary: Bool) -> IosDetailsLine {
        let route: LibraryRoute? =
            switch link {
            case .artist(let id): .artist(id: id)
            case .composer(let id): .composer(id: id)
            case nil: nil
            }
        return IosDetailsLine(name, link: route, secondary: secondary)
    }
}
