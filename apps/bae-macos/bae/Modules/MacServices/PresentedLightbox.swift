import BaeKit
import SwiftUI

/// The lightbox the main window shows over its content: over a candidate's
/// folder images, or over every picture of a library release, which its
/// gallery state reads as the Change cover sheet does.
public enum PresentedLightbox {
    case folder(FolderImagesLightbox)
    case release(CoverGalleryState)

    @MainActor
    func close() {
        switch self {
        case .folder(let lightbox): lightbox.close()
        case .release(let gallery): gallery.cancel()
        }
    }
}
