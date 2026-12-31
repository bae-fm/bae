import BaeKit
import BaeKitServices
import SwiftUI

/// The lightbox the main window shows over its content: over a candidate's
/// folder images, over every picture of a library release, which its
/// gallery state reads as the Change cover sheet does, or over a person's
/// pictures.
public enum PresentedLightbox {
    case folder(FolderImagesLightbox)
    case release(CoverGalleryState)
    case person(PersonLightbox)

    @MainActor
    func close() {
        switch self {
        case .folder(let lightbox): lightbox.close()
        case .release(let gallery): gallery.cancel()
        case .person(let lightbox): lightbox.close()
        }
    }
}
