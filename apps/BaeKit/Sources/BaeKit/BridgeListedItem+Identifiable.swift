import Foundation

extension BridgeListedItem: Identifiable {
    /// The item's id with what it is, so that a work the library holds and a
    /// catalog's item of the same id are two rows.
    public var id: String {
        switch self {
        case .album(let album): "album/\(album.id)"
        case .work(let work): "work/\(work.id)"
        case .cataloguedWork(let work): "catalogued/\(work.workId)"
        case .lacked(let item): "lacked/\(item.id)"
        }
    }
}
