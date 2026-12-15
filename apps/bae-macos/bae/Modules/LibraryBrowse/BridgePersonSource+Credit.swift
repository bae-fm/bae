import BaeKit
import Foundation
import MacServices

extension BridgePersonSource {
    /// The line under a bio that says where it came from.
    var credit: String {
        switch self {
        case .wikipedia: String(localized: "From Wikipedia")
        case .discogs: String(localized: "From Discogs")
        case .musicBrainz: String(localized: "From MusicBrainz")
        }
    }
}
