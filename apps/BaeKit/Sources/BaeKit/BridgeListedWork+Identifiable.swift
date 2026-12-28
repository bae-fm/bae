import Foundation

extension BridgeListedWork: Identifiable {
    /// The row's id with what it is, so that a work the library holds and a
    /// catalog's work of the same id are two rows.
    public var id: String {
        switch self {
        case .credited(let work): "credited/\(work.id)"
        case .catalogued(let work): "catalogued/\(work.workId)"
        case .lacked(let item): "lacked/\(item.id)"
        }
    }
}
