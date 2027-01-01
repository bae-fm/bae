import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("SystemSettingsPage")

/// A page of System Settings that bae opens.
public enum SystemSettingsPage {
    /// Where the person signs in to iCloud and manages its space. coven
    /// connects again by itself after a sign-in and retries full storage,
    /// so bae runs nothing when the person returns.
    case appleAccount
    /// Where the person lets bae use the local network.
    case localNetwork

    private var url: URL {
        switch self {
        case .appleAccount:
            URL(
                string:
                    "x-apple.systempreferences:com.apple.systempreferences.AppleIDSettings"
            )!
        case .localNetwork:
            URL(
                string:
                    "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_LocalNetwork"
            )!
        }
    }

    /// Open the page, and say so when System Settings did not open.
    @MainActor
    public func open(
        _ openURL: OpenURLAction,
        onFailure: @escaping @MainActor (DisplayError) -> Void
    ) {
        let settings = url
        openURL(settings) { opened in
            guard !opened else { return }
            logger.warning("nothing opened System Settings at \(settings)")
            onFailure(
                DisplayError(
                    line: String(
                        localized: "System Settings did not open.",
                        comment:
                            "Settings: shown when Open System Settings… did not open System Settings."
                    )
                )
            )
        }
    }
}
