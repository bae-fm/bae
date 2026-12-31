import BaeKit
import BaeKitStore
import Foundation
import Observation

/// The lightbox over a person's page: core's read of the pictures it shows,
/// and the one of them the person looks at. The read asks the sources while
/// the lightbox is open, and closing the lightbox ends it.
@MainActor
@Observable
public final class PersonLightbox: Identifiable {
    /// What the lightbox shows.
    public enum Content: Equatable {
        /// No picture yet, and core is still asking.
        case waiting
        case pictures(PersonLightboxPictures)
        /// No picture to show, and what the lightbox says in its place.
        case message(PersonLightboxMessage)
    }

    private let personId: String
    /// The person's name, for the words of a lightbox with no picture.
    private let name: String
    private let sources: PersonSources
    /// Where the read's opening counts.
    private let unanswered: UnansweredCount?
    /// Where a failed read goes besides `failure`, for a lightbox that has no
    /// notice of its own.
    private let onFailure: (any Error) -> Void
    private let reader = AsyncSubscriptionReader<BridgePersonGallery>()
    /// The picture the person looks at; nil until there is one. A picture
    /// that arrives later doesn't replace it.
    private var chosen: String?

    public init(
        personId: String,
        name: String,
        sources: PersonSources,
        counting unanswered: UnansweredCount?,
        onFailure: @escaping (any Error) -> Void = { _ in }
    ) {
        self.personId = personId
        self.name = name
        self.sources = sources
        self.unanswered = unanswered
        self.onFailure = onFailure
    }

    /// Why the read failed; nil while it reads.
    public var failure: DisplayError? { reader.failure }

    public var content: Content {
        switch reader.value {
        case nil, .waiting:
            .waiting
        case .pictures(
            let groups,
            let opensOn,
            let showsStrip,
            let keepsDiscogsLine
        ):
            .pictures(
                PersonLightboxPictures(
                    groups: groups,
                    chosen: chosen,
                    opensOn: opensOn,
                    showsStrip: showsStrip,
                    keepsDiscogsLine: keepsDiscogsLine
                )
            )
        case .unreachable(let sources):
            .message(.unreachable(sources))
        case .discogsNeedsKey:
            .message(.discogsNeedsKey)
        case .noPictures:
            .message(.none(of: name))
        }
    }

    /// Read the pictures, again after a read that failed.
    public func open() {
        reader.open(
            counting: unanswered,
            { [sources, personId] in try await sources.gallery(personId) },
            onValue: { [weak self] in self?.receive($0) },
            onError: { [weak self] in self?.onFailure($0) }
        )
    }

    /// End the read, and with it what core asks the sources. The lightbox
    /// keeps its pictures, which it shows while it fades out.
    public func close() {
        reader.suspend()
    }

    /// Show the picture `id` names.
    public func show(_ id: String) {
        chosen = id
    }

    /// Keep the picture the person looks at while core still lists it, and
    /// open on the one core names otherwise.
    private func receive(_ gallery: BridgePersonGallery) {
        guard case .pictures(let groups, let opensOn, _, _) = gallery else {
            chosen = nil
            return
        }
        let isListed = groups.contains { group in
            group.pictures.contains { $0.id == chosen }
        }
        if !isListed { chosen = opensOn.id }
    }
}

/// The pictures of a person's lightbox, worded.
public struct PersonLightboxPictures: Equatable {
    /// The pictures from one place, under its name. A group `waiting` for its
    /// source's answer has none.
    public struct Group: Equatable, Identifiable {
        public let title: String
        public let pictures: [Picture]
        public let waiting: Bool

        public var id: String { title }
    }

    public struct Picture: Equatable, Identifiable {
        public let id: String
        /// Where the picture is from, as the caption and VoiceOver say it.
        public let caption: String
        public let image: ImageContent
        /// The page Discogs' data notice opens under a picture from Discogs.
        public let discogsPage: URL?
        /// The pictures before and after it; nil for a lone picture.
        public let neighbours: BridgePersonGalleryNeighbours?
    }

    public let groups: [Group]
    /// The picture the lightbox shows.
    public let shown: Picture
    public let showsStrip: Bool
    /// The line for Discogs' data notice under the caption; nil when no
    /// picture is from Discogs.
    public let discogsLine: LightboxDiscogsLine?

    init(
        groups: [BridgePersonGalleryGroup],
        chosen: String?,
        opensOn: BridgePersonGalleryPicture,
        showsStrip: Bool,
        keepsDiscogsLine: Bool
    ) {
        self.groups = groups.map(Group.init)
        shown =
            self.groups.lazy.flatMap(\.pictures).first { $0.id == chosen }
            ?? Picture(opensOn)
        self.showsStrip = showsStrip
        discogsLine =
            keepsDiscogsLine
            ? LightboxDiscogsLine(page: shown.discogsPage) : nil
    }
}

extension PersonLightboxPictures.Group {
    fileprivate init(_ group: BridgePersonGalleryGroup) {
        switch group {
        case .library:
            title = localizedCoreString("ui.person.lightbox.kept")
            waiting = false
        case .source(let source, _):
            title = source.name
            waiting = false
        case .waiting(let source):
            title = source.name
            waiting = true
        }
        pictures = group.pictures.map(PersonLightboxPictures.Picture.init)
    }
}

extension BridgePersonGalleryGroup {
    /// The group's pictures; none while its source is still asked.
    public var pictures: [BridgePersonGalleryPicture] {
        switch self {
        case .library(let pictures), .source(_, let pictures): pictures
        case .waiting: []
        }
    }
}

extension PersonLightboxPictures.Picture {
    fileprivate init(_ picture: BridgePersonGalleryPicture) {
        id = picture.id
        switch picture.image {
        case .kept(let kept):
            caption = localizedCoreString("ui.person.lightbox.kept.caption")
            image = .libraryImage(kept)
        case .source(let source, let url):
            caption = localizedCoreString(
                "ui.person.lightbox.source.caption",
                source.name
            )
            image = .sourcePicture(url: url)
        }
        discogsPage = picture.discogsPage
        neighbours = picture.neighbours
    }
}

/// What a lightbox with no picture of a person says.
public struct PersonLightboxMessage: Equatable {
    public let title: String
    public let detail: String?

    static func unreachable(_ sources: [BridgeFetchedSource]) -> Self {
        Self(
            title: localizedCoreString(
                "ui.person.lightbox.unreachable",
                sources.named()
            ),
            detail: nil
        )
    }

    static var discogsNeedsKey: Self {
        Self(
            title: BridgeFetchedSource.discogs.name,
            detail: localizedCoreString("ui.person.lightbox.needs_key")
        )
    }

    static func none(of person: String) -> Self {
        Self(
            title: localizedCoreString("ui.person.lightbox.none", person),
            detail: nil
        )
    }
}
