import BaeKit
import BaeKitViews
import SwiftUI

/// A page about one thing, opened from the library: the bar with the back
/// button, named by the screen it goes back to (`back`), and the page's
/// actions (`trailing`), such as More; the page's content, which scrolls; and
/// the mini player over the foot (`nowPlaying`). Content that fills the
/// page, such as a notice centred in it, takes `iosFillsScreen()`. A page
/// about one thing names it (`subject`) to show in the bar, whose scroll object
/// this screen keeps up to date with how far the content has scrolled. A page
/// that shows long lists asks its scroll view to keep their top row
/// (`keepsTopRowOfLists`).
public struct IosDetailScreen<Trailing: View, Content: View, NowPlaying: View>: View {
    @CountsBody(IosDetailScreen.self)
    private var countsBody

    private let back: Text
    private let bar: IosNavBarContent<Trailing>
    private let content: Content
    private let scroll: IosPageScroll?
    private let keepsTopRowOfLists: Bool
    private let nowPlaying: NowPlaying

    public init(
        back: Text,
        subject: IosBarSubject? = nil,
        keepsTopRowOfLists: Bool = false,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder content: () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.back = back
        bar = .fixed(subject, trailing())
        self.content = content()
        scroll = subject?.scroll
        self.keepsTopRowOfLists = keepsTopRowOfLists
        self.nowPlaying = nowPlaying()
    }

    public var body: some View {
        IosScreen(nil, large: false, back: back, bar: bar) {
            GeometryReader { _ in
                if keepsTopRowOfLists {
                    scrolled.keepsTopRowOfLists()
                }
                else {
                    scrolled
                }
            }
            .iosMiniPlayerInset {
                nowPlaying
            }
        }
        .countsLayout(countsBody)
    }

    private var scrolled: some View {
        ScrollView {
            content
                .frame(maxWidth: .infinity, alignment: .top)
                .iosFillsScrollView()
                .background {
                    if let scroll {
                        IosPageScrollAnchor(scroll: scroll)
                    }
                }
        }
    }
}

extension IosDetailScreen where Trailing == EmptyView {
    /// The navigation bar reads the subject as it draws.
    public init(
        back: Text,
        scroll: IosPageScroll,
        readingSubject: @escaping @MainActor () -> IosBarSubject?,
        @ViewBuilder content: () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.back = back
        bar = .reading { (readingSubject(), EmptyView()) }
        self.content = content()
        self.scroll = scroll
        keepsTopRowOfLists = false
        self.nowPlaying = nowPlaying()
    }
}
