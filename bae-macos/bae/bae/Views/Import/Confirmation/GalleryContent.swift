import BaeKit
import Foundation

/// One picture of a gallery: what the Change cover sheet's tiles, its
/// preview and the lightbox draw, with the text that names it. The group it
/// is in names its source, so the name says only what the picture shows.
struct GalleryPicture: LightboxImage {
    /// Identifies the picture among the gallery's pictures.
    let id: BridgeCoverKey
    let image: ImageContent
    /// What the picture shows, or for an import's catalog cover its service,
    /// number and what it shows.
    let label: String
    /// The line under the name of an embedded picture: how many audio files
    /// hold it. Other pictures have none.
    let countLine: String?
    /// What saving the picture as the cover selects; none for the saved cover
    /// itself.
    let selection: BridgeCoverSelection?
    /// Whether this picture is the release's saved cover.
    let isCover: Bool
    /// The name of the group the picture is in, which the preview and the
    /// lightbox say it comes from.
    let sourceLabel: String

    static func == (lhs: GalleryPicture, rhs: GalleryPicture) -> Bool {
        lhs.id == rhs.id && lhs.isCover == rhs.isCover
            && lhs.label == rhs.label && lhs.sourceLabel == rhs.sourceLabel
    }
}

/// What a gallery draws, as core's read returns it: each source's pictures in
/// the order the sheet, the strip and the arrows walk them.
struct GalleryContent: Equatable {
    /// Each source's pictures, in the order the sheet, the strip and the
    /// arrows walk them. A catalog's group is `waiting` while this device has
    /// no stored list of the catalog's pictures: it holds at most the saved
    /// cover, and the screen shows the catalog's name with a spinner in place
    /// of the pictures that have yet to arrive.
    var groups: [LightboxGroup<GalleryPicture>]
    /// Whether a catalog links the release or candidate.
    var catalogLinked: Bool
    /// The picture to show first: the saved cover, or the candidate's chosen
    /// cover. The first picture when none.
    var cover: BridgeCoverKey?

    static let empty = GalleryContent(
        groups: [],
        catalogLinked: true,
        cover: nil
    )

    /// Every picture, in the order the groups list them.
    var pictures: [GalleryPicture] { groups.flatMap(\.items) }

    /// The picture `key` names, if the gallery has it.
    func picture(_ key: BridgeCoverKey?) -> GalleryPicture? {
        guard let key else { return nil }
        return pictures.first { $0.id == key }
    }

    /// The picture a gallery that the person has not moved shows: the saved
    /// cover, else the first picture.
    var initial: GalleryPicture? {
        picture(cover) ?? pictures.first
    }

    /// The picture that the person is on, `focused` unless the gallery no
    /// longer has it.
    func shown(_ focused: BridgeCoverKey?) -> GalleryPicture? {
        picture(focused) ?? initial
    }

    /// Where `picture` sits among all pictures, from zero.
    func position(of picture: GalleryPicture) -> Int? {
        pictures.firstIndex { $0.id == picture.id }
    }

    /// The pictures before and after `picture`, wrapping around the ends;
    /// none for a lone picture.
    func neighbors(of picture: GalleryPicture) -> LightboxNeighbors<
        BridgeCoverKey
    >? {
        let all = pictures
        guard all.count > 1, let index = position(of: picture) else {
            return nil
        }
        return LightboxNeighbors(
            previous: all[(index + all.count - 1) % all.count].id,
            next: all[(index + 1) % all.count].id
        )
    }

    /// Where the lightbox stands with `focused` shown, or nothing while the
    /// gallery has no picture.
    func place(shown focused: BridgeCoverKey?) -> LightboxPlace<GalleryPicture>?
    {
        guard let current = shown(focused) else { return nil }
        return LightboxPlace(
            groups: groups,
            current: current,
            neighbors: neighbors(of: current)
        )
    }
}

extension GalleryContent {
    /// The picture a release gallery's `picture` is, in the group named
    /// `source`.
    fileprivate static func picture(
        _ picture: BridgeReleasePicture,
        in source: String
    ) -> GalleryPicture {
        var countLine: String?
        let label: String
        switch picture.name {
        case .cover: label = String(localized: "Picture")
        case .file(let name): label = name
        case .embedded(let pictureType, let fileCount):
            label = localizedCoreString(
                bridgeCoverImageTypeKey(imageType: pictureType)
            )
            countLine = localizedCoreString(
                "core.cover.embedded.files",
                Int(fileCount)
            )
        case .catalog(let name): label = coverPictureName(label: name)
        }
        return GalleryPicture(
            id: picture.key,
            image: ImageContent(bridge: picture.image),
            label: label,
            countLine: countLine,
            selection: picture.selection,
            isCover: picture.isCover,
            sourceLabel: source
        )
    }

    /// A library release's gallery as core read it.
    init(_ gallery: BridgeReleaseGallery) {
        func group(
            _ title: String,
            _ pictures: [BridgeReleasePicture],
            source: String? = nil,
            waiting: Bool = false
        ) -> LightboxGroup<GalleryPicture>? {
            guard !pictures.isEmpty || waiting else { return nil }
            return LightboxGroup(
                title: title,
                items: pictures.map { Self.picture($0, in: source ?? title) },
                waiting: waiting
            )
        }
        let saved = gallery.cover.map { [$0] } ?? []
        let groups =
            [
                group(
                    String(localized: "Cover"),
                    saved,
                    source: String(localized: "Library")
                ),
                group(String(localized: "Release files"), gallery.files),
                group(String(localized: "Embedded"), gallery.embedded),
            ]
            .compactMap { $0 }
            + gallery.catalogs.compactMap {
                group($0.sourceName, $0.pictures, waiting: !$0.listed)
            }
        let all = gallery.cover.map { [$0] } ?? []
        let cover =
            (all + gallery.files + gallery.embedded
            + gallery.catalogs.flatMap(\.pictures))
            .first(where: \.isCover)?
            .key
        self.init(
            groups: groups,
            catalogLinked: gallery.catalogLinked,
            cover: cover
        )
    }

    /// An import candidate's gallery as core read it: the catalogs' covers in
    /// one group, each named by its service, number and what it shows, the
    /// folder's images and the embedded pictures.
    init(_ gallery: BridgeCoverGallery) {
        func pictures(
            _ covers: [BridgeGalleryCover],
            in source: String
        ) -> [GalleryPicture] {
            covers.map { cover in
                var countLine: String?
                let label: String
                let selection: BridgeCoverSelection
                switch cover.label {
                case .file(let name, let chosen):
                    label = name
                    selection = chosen
                case .embedded(let pictureType, let fileCount, let chosen):
                    label = localizedCoreString(
                        bridgeCoverImageTypeKey(imageType: pictureType)
                    )
                    countLine = localizedCoreString(
                        "core.cover.embedded.files",
                        Int(fileCount)
                    )
                    selection = chosen
                case .remote(let sourceName, let name, let chosen):
                    label = coverLabelText(sourceName: sourceName, label: name)
                    selection = chosen
                }
                return GalleryPicture(
                    id: cover.key,
                    image: ImageContent(bridge: cover.image),
                    label: label,
                    countLine: countLine,
                    selection: selection,
                    isCover: false,
                    sourceLabel: source
                )
            }
        }
        let groups = [
            (String(localized: "Remote sources"), gallery.remote),
            (String(localized: "Release files"), gallery.files),
            (String(localized: "Embedded"), gallery.embedded),
        ]
        .compactMap { title, covers in
            covers.isEmpty
                ? nil
                : LightboxGroup(
                    title: title,
                    items: pictures(covers, in: title)
                )
        }
        self.init(
            groups: groups,
            catalogLinked: gallery.fetch != .unlinked,
            cover: gallery.chosen
        )
    }
}

extension BridgeCoverChoice {
    /// The cover's image, which every slot showing it draws at its own size.
    var imageContent: ImageContent {
        ImageContent(bridge: image)
    }
}
