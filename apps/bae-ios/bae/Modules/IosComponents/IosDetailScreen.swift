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
    private let bar: IosNavBarContent<Trailing>
    private let content: PageContent
    private let scroll: IosPageScroll?
    private let nowPlaying: NowPlaying

    private enum PageContent {
        case fixed(Content)
        case reading(@MainActor () -> Content)
    }

    public init(
        back: Text,
        subject: IosBarSubject? = nil,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder content: () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.back = back
        bar = .fixed(subject, trailing())
        self.content = .fixed(content())
        scroll = subject?.scroll
        self.nowPlaying = nowPlaying()
    }

    /// The navigation bar reads the subject as it draws.
    public init(
        back: Text,
        scroll: IosPageScroll,
        @ViewBuilder trailing: () -> Trailing,
        readingSubject: @escaping @MainActor () -> IosBarSubject?,
        @ViewBuilder content: @escaping @MainActor () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.back = back
        let controls = trailing()
        bar = .reading { _ in (readingSubject(), controls) }
        self.content = .reading(content)
        self.scroll = scroll
        self.nowPlaying = nowPlaying()
    }

    public var body: some View {
        let shown =
            switch content {
            case .fixed(let view): view
            case .reading(let read): read()
            }
        IosScreen(nil, large: false, back: back, bar: bar) {
            GeometryReader { page in
                ScrollView {
                    shown
                        .frame(maxWidth: .infinity, alignment: .top)
                        .environment(\.iosScreenRemainingHeight, page.size.height)
                        .background {
                            if let scroll {
                                IosPageScrollAnchor(scroll: scroll)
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
