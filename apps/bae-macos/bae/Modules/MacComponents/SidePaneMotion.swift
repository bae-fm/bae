import AppKit
import SwiftUI

/// How the side pane springs in beside the active section and out again.
public enum QueuePanelMotion {
    public static let spring = Spring(duration: 0.24, bounce: 0.12)
}

/// The side pane's motion, which the window tells the views of its content
/// area about: the window lays itself out once for where the pane ends and
/// plays the pane's motion as Core Animation springs, and a view in the
/// content area that moves with the pane adds its own springs on the same
/// spring and the same begin time, so the pane and that view move in the same
/// frames.
///
/// A view that cannot move on the compositor (a SwiftUI section, whose layers
/// SwiftUI owns) does not register as a compositor view, and the window then
/// lays it out on each frame of the slide.
@MainActor
public final class SidePaneMotion {
    public init() {}

    /// How many times the window has toggled the pane. A view reads it to
    /// find a toggle it has not seen.
    public private(set) var serial = 0
    /// The time the springs of the last toggle begin, in the media time;
    /// nil from the toggle until the window or a view that moves with the
    /// pane first needs it.
    private var begin: CFTimeInterval?
    /// How many of the window's springs of the pane have not ended: a toggle
    /// while the pane moves adds one that runs beside the one before.
    private var runningSprings = 0
    /// How many views in the content area move on the compositor with the
    /// pane.
    private var compositorViews = 0

    /// Whether the content area has a view that moves with the pane on the
    /// compositor, so that the window sets the content's final width at
    /// once.
    public var contentMovesOnCompositor: Bool { compositorViews > 0 }

    /// The window toggled the pane: its springs begin once everything they
    /// move has been laid out.
    public func toggled() {
        serial += 1
        begin = nil
        runningSprings += 1
    }

    /// Core Animation ran the completion of one of the window's springs of
    /// the pane.
    public func springEnded() {
        runningSprings -= 1
    }

    /// The time the springs of the last toggle begin, read once for the
    /// toggle: the window reads it after it has laid out and the first view
    /// that moves with the pane reads it after its layout pass, so that a
    /// slow first layout (it mounts the pane, builds cards, decodes covers)
    /// runs before the begin time and no part of the spring is skipped.
    public func beginTime() -> CFTimeInterval {
        if let begin { return begin }
        let now = CACurrentMediaTime()
        begin = now
        return now
    }

    /// Whether the springs of the last toggle still run, which a view that
    /// took no part in the toggle asks when it builds while they run.
    public var isMoving: Bool { runningSprings > 0 }

    /// A view that moves with the pane on the compositor is in the window,
    /// or leaves it.
    public func registerCompositorView() {
        compositorViews += 1
    }

    public func unregisterCompositorView() {
        compositorViews -= 1
    }
}

extension EnvironmentValues {
    /// The window's side pane motion, nil outside the main window.
    @Entry
    public var sidePaneMotion: SidePaneMotion?
}
