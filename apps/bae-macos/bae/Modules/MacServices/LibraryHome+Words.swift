import BaeKit
import Foundation

extension LibraryHome {
    /// The home's name: what the Storage Manager's column says of a release
    /// there, its filter's last segment, and where an import goes.
    public var name: String {
        switch self {
        case .cloud: String(localized: "Cloud")
        case .thisComputer: String(localized: "This Mac")
        case .computer(let name): name
        }
    }

    /// What a release's Storage sheet says of a release there.
    public var restingLine: String {
        switch self {
        case .cloud: String(localized: "In cloud")
        case .thisComputer: String(localized: "On this Mac")
        case .computer(let name): String(localized: "On \(name)")
        }
    }

    /// The action that moves a local release there. The Mac that keeps the
    /// library moves none.
    public var moveLabel: String {
        switch self {
        case .cloud, .thisComputer: String(localized: "Move to cloud")
        case .computer(let name): String(localized: "Move to \(name)")
        }
    }

    /// What says that a release's move there failed.
    public var moveFailedLabel: String {
        switch self {
        case .cloud, .thisComputer:
            String(localized: "Could not move to the cloud")
        case .computer(let name):
            String(localized: "Could not move to \(name)")
        }
    }
}
