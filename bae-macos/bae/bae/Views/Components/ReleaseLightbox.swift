import BaeKit
import SwiftUI

/// The lightbox the main window shows over its content: over a candidate's
/// folder images, or over every picture of a library release.
enum PresentedLightbox {
    case folder(FolderImagesLightbox)
    case release(ReleaseLightbox)

    func close() {
        switch self {
        case .folder(let lightbox): lightbox.close()
        case .release(let lightbox): lightbox.close()
        }
    }
}

/// The lightbox over a library release's pictures, grouped by source as the
/// Change cover sheet groups them. The lightbox keeps only the key of the
/// picture the person moved to; core's live query returns the pictures, and
/// the lightbox looks the catalogs up again so that their lists arrive.
@MainActor
@Observable
final class ReleaseLightbox {
    /// The release's pictures, as core's read last returned them.
    private(set) var content: GalleryContent?
    /// The picture the person moved to last; none until they move, which
    /// shows the release's own cover.
    private var focused: BridgeCoverKey?
    private var reader: KeyedDetailReader<BridgeReleaseGallery, String>?
    private var refreshTask: Task<Void, Never>?

    /// Follow the pictures of the release `releaseId`, showing the picture
    /// `focusedImage` names, or its cover first when none.
    init(
        releaseId: String,
        focusedImage: BridgeCoverKey? = nil,
        open: @escaping () -> KeyedDetailQuery<BridgeReleaseGallery, String>,
        refreshCovers: @escaping @Sendable () async throws -> Void,
        onError: @escaping (DisplayError) -> Void
    ) {
        focused = focusedImage
        reader = KeyedDetailReader(
            open: open,
            onValue: { [weak self] _, gallery in
                self?.content = gallery.map(GalleryContent.init)
            },
            onError: { _, error in
                if let failure = DisplayError(error) { onError(failure) }
            }
        )
        reader?.show(releaseId)
        refreshTask = Task {
            do { try await refreshCovers() }
            catch is CancellationError {}
            catch {
                if let failure = DisplayError(error) { onError(failure) }
            }
        }
    }

    /// Where the lightbox stands, once core's read has answered.
    var place: LightboxPlace<GalleryPicture>? {
        content?.place(shown: focused)
    }

    /// Show the picture `key` names.
    func focus(_ key: BridgeCoverKey) {
        focused = key
    }

    func close() {
        refreshTask?.cancel()
        reader?.close()
        reader = nil
    }
}
