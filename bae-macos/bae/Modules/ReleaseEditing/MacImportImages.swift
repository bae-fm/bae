import BaeKit
import BaeKitViews
import SwiftUI

/// The folder's images under their own ruled heading.
struct MacImportImages: View {
    @CountsBody(MacImportImages.self)
    private var countsBody

    let images: [ImportImage]

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            MacFormHeading(title: String(localized: "Images"))
            ImportMappingGallery(images: images)
        }
        .countsLayout(countsBody)
    }
}
