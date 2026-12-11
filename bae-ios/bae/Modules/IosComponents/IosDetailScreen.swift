import BaeKit
import BaeKitViews
import SwiftUI

/// A page about one thing, opened from the library: the bar with the back
/// button, named by the screen it goes back to (`back`), and the page's
/// actions (`trailing`), such as More; the page's content, which scrolls; and
/// the mini player over the foot (`nowPlaying`). Content that fills the
/// page, such as a notice centred in it, takes `iosFillsScreen()`. A page
/// about one thing names it (`subject`) to show in the bar, whose scroll object
/// this screen keeps up to date with how far the content has scrolled.
public struct IosDetailScreen<Trailing: View, Content: View, NowPlaying: View>: View {
    @CountsBody(IosDetailScreen.self)
    private var countsBody

    private let back: Text
    private let subject: IosBarSubject?
    private let trailing: Trailing
    private let content: Content
    private let nowPlaying: NowPlaying

    public init(
        back: Text,
        subject: IosBarSubject? = nil,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder content: () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.back = back
        self.subject = subject
        self.trailing = trailing()
        self.content = content()
        self.nowPlaying = nowPlaying()
    }

    public var body: some View {
        IosScreen(back: back, subject: subject) {
            trailing
        } content: {
            GeometryReader { page in
                ScrollView {
                    content
                        .frame(maxWidth: .infinity, alignment: .top)
                        .environment(\.iosScreenRemainingHeight, page.size.height)
                        .background {
                            if let subject {
                                IosPageScrollAnchor(scroll: subject.scroll)
                            }
                        }
                }
            }
            .safeAreaInset(edge: .bottom, spacing: 0) {
                nowPlaying.iosMiniPlayerPlacement()
            }
        }
        .countsLayout(countsBody)
    }
}
