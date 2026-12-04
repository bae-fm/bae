import AppKit
import SwiftUI

@testable import bae

extension View {
    /// The view as the main window hosts the album grid: with the window's
    /// clock, driven by the screen the view is on, and a resting content
    /// width that is the width the view has, with the side pane closed.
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
        GeometryReader { geometry in
            content
                .environment(\.motionClock, clock)
                .environment(
                    \.mainContentRest,
                    MainContentRest(
                        width: geometry.size.width,
                        sidePaneShown: false
                    )
                )
        }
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
