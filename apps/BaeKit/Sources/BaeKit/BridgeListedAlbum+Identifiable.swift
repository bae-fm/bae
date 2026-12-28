import Foundation

extension BridgeListedAlbum: Identifiable {
    /// The album's id with whether the library holds it, so that an album it
    /// holds and a catalog's album of the same id are two tiles.
    public var id: String {
        switch self {
        case .held(let album): "held/\(album.id)"
        case .lacked(let item): "lacked/\(item.id)"
        }
    }
}
