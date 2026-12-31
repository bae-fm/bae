import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// A person's pictures, full screen over their page: the ones the library
/// keeps, then each source's, which core asks for while the lightbox is open.
/// The person moves between them and closes the lightbox as an album's
/// (`IosAlbumLightbox`), and no picture zooms. With no picture yet, it shows a
/// spinner, and with none to come, the words that say why.
struct IosPersonLightbox: View {
    @CountsBody(IosPersonLightbox.self)
    private var countsBody

    let lightbox: PersonLightbox

    @Environment(\.dismiss)
    private var dismiss
    /// The error behind a failed picture or read, while its Details show.
    @State
    private var details: DisplayError?

    var body: some View {
        content
            .galleryDetails($details)
            .onAppear { lightbox.open() }
            .onDisappear { lightbox.close() }
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var content: some View {
        if let failure = lightbox.failure {
            IosLightbox(label: nil, onClose: { dismiss() }) {
                IosLightboxFailure(
                    retry: { lightbox.open() },
                    details: { details = failure }
                )
            }
        }
        else {
            switch lightbox.content {
            case .waiting:
                IosLightbox(label: nil, onClose: { dismiss() }) {
                    IosSpinner().onStage()
                }
            case .pictures(let pictures):
                GalleryPager(
                    groups: pictures.stripGroups,
                    page: pictures.shown.id,
                    caption: pictures.shown.caption,
                    discogsLine: pictures.discogsLine,
                    showsStrip: pictures.showsStrip,
                    onSelect: { lightbox.show($0) },
                    onDetails: { details = $0 },
                    onClose: { dismiss() }
                )
            case .message(let message):
                IosLightbox(label: nil, onClose: { dismiss() }) {
                    IosLightboxMessage(message, onDone: { dismiss() })
                }
            }
        }
    }
}

extension PersonLightboxPictures {
    /// The groups the strip draws: core's groups in its order.
    fileprivate var stripGroups: [IosGalleryGroup<String>] {
        groups.map { group in
            IosGalleryGroup(
                id: group.id,
                name: group.title,
                pictures: group.pictures.map { picture in
                    GalleryPicture(
                        key: picture.id,
                        name: picture.caption,
                        content: picture.image
                    )
                },
                waiting: group.waiting
            )
        }
    }
}
