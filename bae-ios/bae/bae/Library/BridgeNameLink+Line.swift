import BaeKit

extension BridgeNameLink {
    var line: IosDetailsLine {
        line(secondary: false)
    }

    func line(secondary: Bool) -> IosDetailsLine {
        IosDetailsLine(name, link: link?.route, secondary: secondary)
    }
}

extension BridgePersonLink {
    /// The page the link opens.
    var route: LibraryRoute {
        switch self {
        case .artist(let id): .artist(id: id)
        case .composer(let id): .composer(id: id)
        }
    }
}
