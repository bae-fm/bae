import BaeKit
import Foundation

extension ComputerUnreached {
    /// The notice's title.
    public var title: String {
        switch self {
        case .noAnswer:
            String(
                localized:
                    "The computer that keeps this library does not answer",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        case .localNetworkOff:
            String(
                localized: "bae cannot use your local network",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        }
    }

    /// What the notice says under its title. `keepsTrying` while the attempt
    /// goes on by itself once the computer answers. `turnOn` is the app's own
    /// sentence on where its system turns the local network on.
    public func advice(keepsTrying: Bool, turnOn: String) -> String {
        switch self {
        case .noAnswer:
            [
                String(
                    localized:
                        "Check that it is awake and that the library is open there in bae.",
                    table: "KeptLibrary",
                    bundle: .baeKit
                ),
                keepsTrying
                    ? String(
                        localized: "bae keeps trying.",
                        table: "KeptLibrary",
                        bundle: .baeKit
                    ) : nil,
            ]
            .compactMap { $0 }.joined(separator: " ")
        case .localNetworkOff:
            [
                String(
                    localized:
                        "The computer that keeps this library may be on it.",
                    table: "KeptLibrary",
                    bundle: .baeKit
                ),
                turnOn,
            ]
            .joined(separator: " ")
        }
    }
}
