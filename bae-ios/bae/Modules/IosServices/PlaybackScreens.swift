import SwiftUI

/// Which playback screens are open over the library: the full player, and
/// the Play on sheet over it. The open library reads them to show the
/// pairing sheet and a receiver's refusal where the person is.
@MainActor
@Observable
public final class PlaybackScreens {
    public init() {}

    private enum FullPlayer: Equatable {
        case closed
        case requested
        case presented
    }

    private var fullPlayer: FullPlayer = .closed
    public private(set) var isCastPickerOpen = false

    /// The full player can wait for its readings between a request and its card appearing.
    public var isFullPlayerOpen: Bool { fullPlayer != .closed }
    public var isFullPlayerPresented: Bool { fullPlayer == .presented }

    public func openFullPlayer() {
        if fullPlayer == .closed { fullPlayer = .requested }
    }

    public func fullPlayerDidAppear() {
        if fullPlayer == .requested { fullPlayer = .presented }
    }

    public func closeFullPlayer() {
        fullPlayer = .closed
        isCastPickerOpen = false
    }

    public func setCastPickerOpen(_ open: Bool) {
        isCastPickerOpen = open
    }
}
