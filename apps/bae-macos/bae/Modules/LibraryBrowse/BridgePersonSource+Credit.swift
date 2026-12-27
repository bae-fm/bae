import BaeKit
import Foundation

extension BridgePersonSource {
    /// The line under a bio that says where it came from; none for Discogs,
    /// whose data notice says so.
    var credit: String? {
        switch self {
        case .wikipedia: String(localized: "From Wikipedia")
        case .discogs: nil
        case .musicBrainz: String(localized: "From MusicBrainz")
        }
    }
}
