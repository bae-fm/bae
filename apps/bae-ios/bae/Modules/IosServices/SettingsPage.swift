import SwiftUI

/// The pages Settings opens, in the order it lists them.
public enum SettingsPage: Hashable, CaseIterable {
    case appearance
    case library
    case playback
    case transfers
    case storage
    case about

    public var title: Text {
        switch self {
        case .appearance: Text("Appearance")
        case .library: Text("Library")
        case .playback: Text("Playback")
        case .transfers: Text("Transfers")
        case .storage: Text("Storage")
        case .about: Text("About")
        }
    }
}
