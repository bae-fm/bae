import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The page of an album or a work the library lacks, under its bar, as its
/// read answered. `failureTitle` heads a read that failed, `unlisted` says
/// that the catalogs no longer list the item and bae keeps no page of it,
/// `subject` is what the bar shows of the page, and `content` draws the page
/// under the bar's `scroll`.
struct IosLackedPageScreen<Page, Content: View>: View {
    @CountsBody(IosLackedPageScreen<Page, Content>.self)
    private var countsBody

    let state: DetailReadState<Page>
    let retry: () -> Void
    let back: Text
    let failureTitle: Text
    let unlisted: Text
    let subject: (Page) -> (name: String, picture: IosLibraryRowArt)
    @ViewBuilder
    let content: (Page, IosPageScroll) -> Content

    /// How far the page has scrolled, which only the bar's title reads.
    @State
    private var scroll = IosPageScroll()

    var body: some View {
        IosDetailScreen(back: back, subject: barSubject) {
            EmptyView()
        } content: {
            switch state {
            case .reading:
                EmptyView()
            case .missing:
                IosContentUnavailable(unlisted)
                    .iosFillsScreen()
            case .failed(let error):
                DetailReadFailure(title: failureTitle, error: error, retry: retry)
            case .read(let page):
                content(page, scroll)
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .countsLayout(countsBody)
    }

    /// The item in the bar, once the page has read it.
    private var barSubject: IosBarSubject? {
        guard case .read(let page) = state else { return nil }
        let shown = subject(page)
        return IosBarSubject(name: shown.name, picture: shown.picture, scroll: scroll)
    }
}
