import BaeKit

extension BridgeWorkPage {
    /// The page of a work, the library's or the one of a work it lacks.
    public var route: LibraryRoute {
        switch self {
        case .held(let workId): .work(id: workId)
        case .lacked(let workKey): .lackedWork(workKey: workKey)
        }
    }
}
