import Foundation

extension BridgePictureName {
    /// What the gallery calls the picture: the cover in the app's language, a
    /// file by its file name, an embedded picture by its picture type, and a
    /// catalog's picture by what it shows. `sourceName` is the catalog's
    /// proper name, which only a catalog's picture takes.
    public func text(sourceName: String) -> String {
        switch self {
        case .cover:
            return localizedCoreString("core.gallery.cover")
        case .file(let name):
            return name
        case .embedded(let pictureType, _):
            return localizedCoreString(
                bridgeCoverImageTypeKey(imageType: pictureType)
            )
        case .catalog(let label):
            return catalogPictureText(sourceName: sourceName, label: label)
        }
    }
}

/// What a catalog's picture shows, in the picker's words for its types: the
/// types, else the catalog's comment, else the picture's number among the
/// catalog's. A catalog's lead picture is called by the catalog.
private func catalogPictureText(sourceName: String, label: BridgeCoverLabel)
    -> String
{
    guard case .gallery(_, let position, let types, let comment) = label else {
        return coverLabelText(sourceName: sourceName, label: label)
    }
    if !types.isEmpty {
        return ListFormatter.localizedString(
            byJoining: types.map {
                localizedCoreString(bridgeCoverImageTypeKey(imageType: $0))
            }
        )
    }
    if !comment.isEmpty {
        return comment
    }
    return Int(position).formatted(.number.grouping(.never))
}
