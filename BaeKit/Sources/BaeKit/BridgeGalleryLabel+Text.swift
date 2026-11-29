extension BridgeGalleryLabel {
    /// The gallery item's name: the cover in the app's language, and a file
    /// by its file name.
    public var text: String {
        switch self {
        case .cover: localizedCoreString("core.gallery.cover")
        case .file(let name): name
        }
    }
}
