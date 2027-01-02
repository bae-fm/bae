import SwiftUI

/// Where the library is kept, as the words for a release's storage name it. A
/// release there is on the person's other devices too, and a release that is
/// not there yet is local to one device.
public enum LibraryHome: Equatable, Sendable {
    /// With a storage provider, or with none until the library syncs.
    case cloud
    /// On this computer, which keeps the library. Each release it has is where
    /// the person imported it from, so nothing moves and nothing is pinned.
    case thisComputer
    /// On another of the person's computers, by its name.
    case computer(String)

    /// The home of a library stored at `location`, as core records it; nil
    /// while the library does not sync.
    public init(_ location: BridgeStorageLocation?) {
        switch location {
        case .ownComputer(computer: let name?): self = .computer(name)
        case .ownComputer(computer: nil): self = .thisComputer
        case .s3, .dropbox, .oneDrive, .cloudKit, .storageService, nil:
            self = .cloud
        }
    }
}

extension EnvironmentValues {
    // swiftui-environment-audit: optional
    /// Where the open library is kept; the cloud for a view that no open
    /// library surrounds.
    @Entry
    public var libraryHome = LibraryHome.cloud
}
