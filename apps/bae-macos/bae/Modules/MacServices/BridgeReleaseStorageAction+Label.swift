import BaeKit
import Foundation

extension BridgeReleaseStorageAction {
    /// User-facing label for the action, in a library kept at `home`. Shared
    /// by the album-detail "Manage storage…" sheet and the Storage Manager row
    /// context menu so both sites read the same wording.
    public func label(home: LibraryHome) -> String {
        switch self {
        case .upload: home.moveLabel
        case .moveToThisDevice: String(localized: "Move to This Mac…")
        case .pin: String(localized: "Pin")
        case .unpin: String(localized: "Unpin")
        }
    }

    /// The words for ending a pin that is under way or waiting.
    public static var cancelPinningLabel: String {
        String(localized: "Cancel pinning")
    }
}
