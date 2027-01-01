import Foundation

extension BridgeComputerRoute {
    /// How this device is connected to the computer that keeps the library.
    public var words: String {
        switch self {
        case .localNetwork:
            String(
                localized: "On your local network",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        case .internet:
            String(
                localized: "Over the internet",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        }
    }
}
