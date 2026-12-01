import Foundation

extension BridgeGalleryGroupKind {
    /// The words for a gallery group's source: the heading over its pictures.
    public var title: String {
        switch self {
        case .cover:
            localizedCoreString("core.gallery.cover")
        case .releaseFiles:
            String(
                localized: "Release files",
                table: "Gallery",
                bundle: .module
            )
        case .embedded:
            String(localized: "Embedded", table: "Gallery", bundle: .module)
        case .catalog(let sourceName):
            sourceName
        }
    }
}
