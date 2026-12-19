import Foundation

extension BridgeRatingSystem {
    /// The name Library settings gives the system.
    public var title: String {
        switch self {
        case .stars: String(localized: "Stars")
        case .heart: String(localized: "Heart")
        case .hidden: String(localized: "None")
        }
    }
}
