import BaeKit
import SwiftUI

/// How the side pane springs in beside the active section and out again.
enum QueuePanelMotion {
    static let spring = Spring(duration: 0.24, bounce: 0.12)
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

    /// Reads whether the side pane is docked beside the content. The
    /// window's AppKit layout reads it, so that a toggle of the pane runs no
    /// body that builds the parts again.
    let showSidePane: () -> Bool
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
