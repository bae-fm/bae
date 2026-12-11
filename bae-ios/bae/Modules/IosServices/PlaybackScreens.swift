import SwiftUI

/// Which playback screens are open over the library: the full player, and
/// the Play on sheet over it. The open library reads them to show the
/// pairing sheet and a receiver's refusal where the person is.
@MainActor
@Observable
public final class PlaybackScreens {
    public init() {}

    public private(set) var isFullPlayerOpen = false
    public private(set) var isCastPickerOpen = false

    public func openFullPlayer() {
        isFullPlayerOpen = true
    }

    public func closeFullPlayer() {
        isFullPlayerOpen = false
        isCastPickerOpen = false
    }

    public func setCastPickerOpen(_ open: Bool) {
        isCastPickerOpen = open
    }
}
