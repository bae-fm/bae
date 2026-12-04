import BaeKit

extension BridgeAlbumLine {
    var title: String? {
        switch self {
        case .untitled: nil
        case .titleAlone(let title), .titleAndPeople(let title, _): title
        }
    }

    var artistLine: BridgeCreditLine? {
        switch self {
        case .titleAlone: nil
        case .untitled(let artistLine): artistLine
        case .titleAndPeople(_, let artistLine): artistLine
        }
    }
}
