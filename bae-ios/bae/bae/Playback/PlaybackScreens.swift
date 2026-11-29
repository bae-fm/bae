import SwiftUI

/// Which playback screens are open over the library: the full player, and
/// the Play on sheet over it. The open library reads them to show the
/// pairing sheet and a receiver's refusal where the person is.
@MainActor
@Observable
final class PlaybackScreens {
    private(set) var isFullPlayerOpen = false
    private(set) var isCastPickerOpen = false

    func openFullPlayer() {
        isFullPlayerOpen = true
    }

    func closeFullPlayer() {
        isFullPlayerOpen = false
        isCastPickerOpen = false
    }

    func setCastPickerOpen(_ open: Bool) {
        isCastPickerOpen = open
    }
}
