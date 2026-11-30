import SwiftUI

/// How the side pane springs in beside the active section and out again.
enum QueuePanelMotion {
    static let spring = Animation.spring(duration: 0.24, bounce: 0.12)
}

/// The main window's content area as it is once the side pane comes to
/// rest. It changes as soon as the pane is toggled, so a view that lays
/// itself out for it, as the album grid does, can move to its final layout
/// on the pane's spring. Its width follows the window's as the window
/// resizes.
struct MainContentRest: Equatable {
    let width: CGFloat
    /// Whether the side pane is open, or opening.
    let sidePaneShown: Bool
}

extension EnvironmentValues {
    /// Nil outside the main window.
    @Entry
    var mainContentRest: MainContentRest?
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

    /// The width of the row that holds the content and the side pane.
    @State
    private var rowWidth: CGFloat?

    var body: some View {
        // SwiftUI reads accessibility elements top to bottom, which would read
        // the side pane's tabs before the library heading above them. The
        // boards read the title bar, the content, the side pane, then the bar.
        VStack(spacing: 0) {
            titleBar()
                .accessibilitySortPriority(2)

            HStack(spacing: 0) {
                content()
                    .frame(maxWidth: .infinity)
                    .accessibilitySortPriority(1)
                    .environment(
                        \.mainContentRest,
                        rowWidth.map {
                            MainContentRest(
                                width: $0
                                    - (showSidePane
                                        ? MacSidePaneLayout.width : 0),
                                sidePaneShown: showSidePane
                            )
                        }
                    )

                // Docked so the content reflows beside it during drags.
                if showSidePane {
                    queuePanel()
                        .transition(.move(edge: .trailing))
                }
            }
            .animation(QueuePanelMotion.spring, value: showSidePane)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.width
            } action: {
                rowWidth = $0
            }

            nowPlayingBar()
        }
        // The board draws the lights 6 pt right and 7 pt down from AppKit's
        // place, beside the title bar's controls.
        .modifier(TrafficLightOffset(xOffset: 6, yOffset: 7))
    }
}
