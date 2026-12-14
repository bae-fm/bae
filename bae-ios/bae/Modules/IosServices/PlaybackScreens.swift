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
        case presented(castPickerOpen: Bool)
    }

    private var fullPlayer: FullPlayer = .closed

    /// The full player can wait for its readings between a request and its card appearing.
    public var isFullPlayerOpen: Bool { fullPlayer != .closed }
    public var isFullPlayerPresented: Bool {
        if case .presented = fullPlayer { return true }
        return false
    }
    public var isCastPickerOpen: Bool { fullPlayer == .presented(castPickerOpen: true) }

    public func openFullPlayer() {
        if fullPlayer == .closed { fullPlayer = .requested }
    }

    public func fullPlayerDidAppear() {
        if fullPlayer == .requested { fullPlayer = .presented(castPickerOpen: false) }
    }

    public func closeFullPlayer() {
        fullPlayer = .closed
    }

    /// Only the presented player has a Play on sheet to open or close.
    public func setCastPickerOpen(_ open: Bool) {
        if isFullPlayerPresented { fullPlayer = .presented(castPickerOpen: open) }
    }
}
