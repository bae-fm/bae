import AppKit
import BaeKit
import SwiftUI

/// Both seek bars draw their entire timeline from their playback line.
/// SwiftUI hands the native view each new line, appearance, preferences and
/// callbacks; the view and the render server move along the line.
struct MacSeekBar: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.lineClock)
    private var clock

    /// `nil` while nothing plays.
    let line: PlaybackLine?
    /// The parts of the playing track whose bytes are here; `nil` for a
    /// preview, and while no track plays.
    var buffered: LatestSource<BridgeTrackBuffered>?
    let showRemainingTime: Bool
    /// Whether the labels read "0:00" while `source` is `nil`.
    var showsIdleClock = false
    let onSeek: (Double) -> Void
    let onToggleRemainingTime: (() -> Void)?

    func makeNSView(context _: Context) -> SeekBarNSView {
        let view = SeekBarNSView(
            showsRemainingTimeToggle: onToggleRemainingTime != nil,
            accent: NSColor(accent.color(in: colorScheme)),
            clock: clock
        )
        apply(to: view)
        return view
    }

    func updateNSView(_ view: SeekBarNSView, context _: Context) {
        apply(to: view)
    }

    static func dismantleNSView(_ view: SeekBarNSView, coordinator _: ()) {
        view.stopFollowing()
    }

    private func apply(to view: SeekBarNSView) {
        view.accent = NSColor(accent.color(in: colorScheme))
        view.onSeek = onSeek
        view.onToggleRemainingTime = onToggleRemainingTime
        view.showRemainingTime = showRemainingTime
        view.showsIdleClock = showsIdleClock
        view.follow(line, held: buffered)
    }
}
