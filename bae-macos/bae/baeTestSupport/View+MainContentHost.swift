import AppKit
import BaeKit
import SwiftUI

@testable import bae

extension View {
    /// The view as the main window hosts the album grid: with the window's
    /// clock, driven by the screen the view is on, a bug reporter that
    /// records its reports, and no side pane, so the grid lays out for the
    /// width it has.
    func hostedAsMainContent() -> some View {
        MainContentHost { self }
    }
}

private struct MainContentHost<Content: View>: View {
    @State
    private var clock = MotionClock()
    @ViewBuilder
    let content: Content

    var body: some View {
        content
            .environment(\.motionClock, clock)
            .environment(BugReports.recording())
            .background(ClockScreen(clock: clock))
    }
}

/// Attaches `clock` to the view the clock's display link follows.
private struct ClockScreen: NSViewRepresentable {
    let clock: MotionClock

    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        clock.attach(to: view)
        return view
    }

    func updateNSView(_ view: NSView, context: Context) {}
}
