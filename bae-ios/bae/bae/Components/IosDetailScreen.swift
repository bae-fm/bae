import BaeKit
import SwiftUI

/// A page about one thing, opened from the library: the bar with the back
/// button, named by the screen it goes back to (`back`), and the page's
/// actions (`trailing`), such as More; the page's content, which scrolls; and
/// the mini player over the foot (`nowPlaying`). Content that fills the
/// page, such as a notice centred in it, takes `iosFillsScreen()`.
struct IosDetailScreen<Trailing: View, Content: View, NowPlaying: View>: View {
    private let back: Text
    private let backLabel: Text?
    private let trailing: Trailing
    private let content: Content
    private let nowPlaying: NowPlaying

    init(
        back: Text,
        backLabel: Text? = nil,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder content: () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.back = back
        self.backLabel = backLabel
        self.trailing = trailing()
        self.content = content()
        self.nowPlaying = nowPlaying()
    }

    var body: some View {
        IosScreen(back: back, backLabel: backLabel) {
            trailing
        } content: {
            GeometryReader { page in
                ScrollView {
                    content
                        .frame(maxWidth: .infinity, alignment: .top)
                        .environment(\.iosScreenRemainingHeight, page.size.height)
                }
            }
            .safeAreaInset(edge: .bottom, spacing: 0) {
                nowPlaying.iosMiniPlayerPlacement()
            }
        }
    }
}
