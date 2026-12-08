import BaeKit
import SwiftUI

/// How the side pane springs in beside the active section and out again.
enum QueuePanelMotion {
    static let spring = Spring(duration: 0.24, bounce: 0.12)
}

/// How the main window's content area stands once the side pane comes to
/// rest, beside how it stands now. It changes as soon as the pane is toggled,
/// so a view that lays itself out for it, as the album grid does, can move to
/// its final layout on the pane's spring. The window sets it on its clock in
/// each layout pass (`MotionClock.contentRest`), and the view reads it in its
/// own layout pass with its own width.
struct MainContentRest: Equatable {
    /// How many points narrower the content stands once the pane comes to
    /// rest than it stands now: the part of the pane's width the pane has
    /// still to cover, less than 0 while the pane closes.
    let narrowing: CGFloat
    /// Whether the side pane is open, or opening.
    let sidePaneShown: Bool
}

/// The main window's layout: the title bar, the active section beside the
/// docked side pane, and the now playing bar along the bottom. The caller supplies
/// each part; `MacMainWindowContainer` reads the stores for them.
struct MacMainWindow<
    TitleBar: View,
    Content: View,
    QueuePanel: View,
    NowPlayingBar: View
>: View {
    @CountsBody(MacMainWindow.self)
    private var countsBody

    /// Whether the side pane is docked beside the content.
    let showSidePane: Bool
    @ViewBuilder
    let titleBar: () -> TitleBar
    @ViewBuilder
    let content: () -> Content
    @ViewBuilder
    let queuePanel: () -> QueuePanel
    @ViewBuilder
    let nowPlayingBar: () -> NowPlayingBar

    var body: some View {
        // SwiftUI reads accessibility elements top to bottom, which would read
        // the side pane's tabs before the library heading above them. The
        // boards read the title bar, the content, the side pane, then the bar.
        MacMainWindowLayout(
            showSidePane: showSidePane,
            parts: MacMainWindowParts(
                titleBar: AnyView(titleBar()),
                content: AnyView(
                    content().frame(maxWidth: .infinity, maxHeight: .infinity)
                ),
                queuePanel: AnyView(queuePanel()),
                nowPlayingBar: AnyView(nowPlayingBar())
            )
        )
        // The board draws the lights 6 pt right and 7 pt down from AppKit's
        // place, beside the title bar's controls.
        .modifier(TrafficLightOffset(xOffset: 6, yOffset: 7))
        .countsLayout(countsBody)
    }
}
