import Foundation

extension BridgeGalleryGroupKind {
    /// The words for a gallery group's source: the heading over its pictures.
    public var title: String {
        switch self {
        case .cover:
            localizedCoreString("core.gallery.cover")
        case .releaseFiles:
            String(
                localized: "Your files",
                table: "Gallery",
                bundle: .baeKit
            )
        case .embedded:
            String(localized: "Embedded", table: "Gallery", bundle: .baeKit)
        #if os(macOS)
            case .catalog(let sourceName):
                sourceName
        #endif
        }
    }
}
