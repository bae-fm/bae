import Foundation

/// What the picker calls a catalog's image, worded from the `Core` messages:
/// "Cover Art Archive", "Cover Art Archive (album)" for the album's release
/// group, or the parts of a gallery entry (service, catalog reference,
/// number, what it shows, the catalog's comment) between the language's
/// separator.
public func coverLabelText(sourceName: String, label: BridgeCoverLabel)
    -> String
{
    switch label {
    case .lead(let releaseGroup, _):
        guard releaseGroup else { return sourceName }
        return localizedCoreString(
            "core.cover.label.release_group",
            sourceName
        )
    case .gallery(let reference, let position, let types, let comment):
        var parts = [sourceName]
        if let reference {
            parts.append("[\(reference)]")
        }
        parts.append(Int(position).formatted(.number.grouping(.never)))
        if !types.isEmpty {
            let words = types.map {
                localizedCoreString(bridgeCoverImageTypeKey(imageType: $0))
            }
            parts.append(ListFormatter.localizedString(byJoining: words))
        }
        if !comment.isEmpty {
            parts.append(comment)
        }
        return parts.joined(
            separator: localizedCoreString("core.cover.label.separator")
        )
    }
}

/// What a catalog's picture shows, for a place whose group names the catalog:
/// the types the archive gives it ("Front", "Back and Booklet"), the catalog's
/// comment when it gives none, and "Other" when it gives neither. A lead image
/// is the front, and the album's own is the front "(album)".
public func coverPictureName(label: BridgeCoverLabel) -> String {
    let word = { (type: BridgeCoverImageType) in
        localizedCoreString(bridgeCoverImageTypeKey(imageType: type))
    }
    switch label {
    case .lead(let releaseGroup, let pictureType):
        let shows = word(pictureType)
        guard releaseGroup else { return shows }
        return localizedCoreString("core.cover.label.release_group", shows)
    case .gallery(_, _, let types, let comment):
        if !types.isEmpty {
            return ListFormatter.localizedString(byJoining: types.map(word))
        }
        return comment.isEmpty ? word(.other) : comment
    }
}
