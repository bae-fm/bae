import Foundation

extension BridgePictureName {
    /// What the gallery calls the picture: the cover in the app's language, a
    /// file by its file name, an embedded picture by its picture type, and, on
    /// the Mac, a catalog's picture by what it shows.
    public func text() -> String {
        switch self {
        case .cover:
            return localizedCoreString("core.gallery.cover")
        case .file(let name):
            return name
        case .embedded(let pictureType, _):
            return localizedCoreString(
                bridgeCoverImageTypeKey(imageType: pictureType)
            )
        #if os(macOS)
            case .catalog(let label):
                return CoverPictureName.text(for: label)
        #endif
        }
    }
}
