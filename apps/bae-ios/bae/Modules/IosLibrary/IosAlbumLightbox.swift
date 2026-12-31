import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// A release's gallery, full screen over the album page: the pictures core
/// gives the release, grouped by source, open on the release's cover. The
/// person swipes between them or taps a thumbnail in the strip, pinches or
/// double-taps one to zoom, and closes it with Close, a tap off the pictures
/// or a drag down.
struct IosAlbumLightbox: View {
    @CountsBody(IosAlbumLightbox.self)
    private var countsBody

    let releaseId: String

    @Environment(Library.self)
    private var library
    @Environment(\.dismiss)
    private var dismiss
    /// The error behind a failed picture or read, while its Details show.
    @State
    private var details: DisplayError?
    /// The picture the person moved to, which the read focuses; nil until
    /// they move, which shows the release's cover.
    @State
    private var chosen: BridgeCoverKey?

    var body: some View {
        DetailReadContainer(
            id: GalleryRequest(releaseId, focus: chosen),
            open: { library.releaseGallery() }
        ) { state, retry in
            switch state {
            case .reading:
                IosLightbox(label: nil, onClose: { dismiss() }) {
                    IosLightboxWait()
                }
            case .read(let gallery):
                if let shown = gallery.shown {
                    // The pager shows the page the person moved to at once,
                    // while the read that follows it catches up.
                    GalleryPager(
                        groups: gallery.stripGroups,
                        page: chosen ?? shown.picture.key,
                        caption: GalleryPicture(shown.picture).name,
                        discogsLine: gallery.keepsDiscogsLine
                            ? LightboxDiscogsLine(page: shown.discogsPage) : nil,
                        showsStrip: gallery.showsStrip,
                        onSelect: { chosen = $0 },
                        onDetails: { details = $0 },
                        onClose: { dismiss() }
                    )
                }
                else {
                    Color.clear.onAppear { dismiss() }
                }
            case .missing:
                Color.clear.onAppear { dismiss() }
            case .failed(let error):
                IosLightbox(label: nil, onClose: { dismiss() }) {
                    IosLightboxFailure(retry: retry, details: { details = error })
                }
            }
        }
        .galleryDetails($details)
        .countsLayout(countsBody)
    }
}
