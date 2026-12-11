import BaeKit

extension BridgePersonLink {
    /// The page the link opens.
    public var route: LibraryRoute {
        switch self {
        case .artist(let id): .artist(id: id)
        case .composer(let id): .composer(id: id)
        }
    }
}
