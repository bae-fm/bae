import BaeKit

extension BridgeAlbumLine {
    public var title: String? {
        switch self {
        case .untitled: nil
        case .titleAlone(let title), .titleAndPeople(let title, _): title
        }
    }

    public var artistLine: BridgeCreditLine? {
        switch self {
        case .titleAlone: nil
        case .untitled(let artistLine): artistLine
        case .titleAndPeople(_, let artistLine): artistLine
        }
    }
}
