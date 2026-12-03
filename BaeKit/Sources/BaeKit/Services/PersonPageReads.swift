import Foundation
import Observation

/// The live reads of a person's page: its head, the sections it has with
/// their counts, the rows of one section, the person's texts and the
/// library's languages. Each is one query the page draws as it answers.
public final class PersonPageReads: Sendable, Observable {
    /// The page's head, named by an artist id.
    public let head: @Sendable () -> DetailQuery<BridgePersonHead>
    /// The sections the page of an artist has, with how many of each one's
    /// tiles or rows the page shows, for a page that fits `tilesPerRow`
    /// tiles in a row.
    public let sections:
        @Sendable (_ artistId: String, _ tilesPerRow: UInt64) -> PulledValues<
            BridgePersonSections
        >
    /// The bio and links the page of an artist shows for a device set to
    /// `deviceLanguage`, a language tag. Fails for a tag that is no language.
    public let shownText:
        @Sendable (_ artistId: String, _ deviceLanguage: String) throws
            -> PulledValues<BridgePersonShownText>
    /// The bio and links the editor's fields show, for the person and
    /// library language a request names.
    public let editText:
        @Sendable () -> KeyedDetailQuery<
            BridgePersonEditText, BridgePersonEditTextRequest
        >
    /// The library's languages, in order.
    public let languages: @Sendable () -> PulledValues<BridgeLibraryLanguages>
    /// The pictures kept for an artist.
    public let pictures:
        @Sendable (_ artistId: String) -> PulledValues<
            BridgePersonPictures
        >
    /// The picture `pictureId` kept for an artist; `nil` once it is removed.
    public let keptPicture:
        @Sendable (_ artistId: String, _ pictureId: String) -> PulledValues<
            BridgePersonPicture?
        >
    /// Whether the library keeps a copy of the source picture at `url` for an
    /// artist.
    public let keptSourcePicture:
        @Sendable (_ artistId: String, _ url: String) -> PulledValues<
            BridgeKeptSourcePicture
        >
    /// The reads of the people a merge's finder finds for a text, everyone
    /// but the artist whose page the merge starts on.
    public let mergeFinder:
        @Sendable (_ artistId: String, _ text: String)
            -> BridgeListQueries<BridgeMergeCandidate>
    /// What merging two people shows before anything merges; `nil` when
    /// the library lacks either as a person of their own.
    public let mergePreview:
        @Sendable (_ firstId: String, _ secondId: String) -> PulledValues<
            BridgeMergePreview?
        >
    /// The reads of the tiles of an Albums or role section: its view, which
    /// follows the rows on screen, and its count.
    public let albumQueries:
        @Sendable (
            _ artistId: String,
            _ section: BridgePersonSectionKind
        ) -> BridgeListQueries<BridgeAlbumAppearance>
    /// The reads of the rows of a Members or Member of section.
    public let memberQueries:
        @Sendable (_ artistId: String, _ section: BridgePersonSectionKind)
            -> BridgeListQueries<BridgePersonMember>
    /// The reads of the rows of the Works section.
    public let workQueries:
        @Sendable (_ artistId: String)
            -> BridgeListQueries<BridgeComposerDetailRow>

    public init(
        head:
            @escaping @Sendable () -> DetailQuery<BridgePersonHead> = {
                fatalError("Person page reads are not installed")
            },
        sections:
            @escaping @Sendable (String, UInt64) -> PulledValues<
                BridgePersonSections
            > = { _, _ in fatalError("Person page reads are not installed") },
        shownText:
            @escaping @Sendable (String, String) throws -> PulledValues<
                BridgePersonShownText
            > = { _, _ in fatalError("Person page reads are not installed") },
        editText:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgePersonEditText, BridgePersonEditTextRequest
            > = { fatalError("Person page reads are not installed") },
        languages:
            @escaping @Sendable () -> PulledValues<BridgeLibraryLanguages> = {
                fatalError("Person page reads are not installed")
            },
        pictures:
            @escaping @Sendable (String) -> PulledValues<BridgePersonPictures> =
            { _ in fatalError("Person page reads are not installed") },
        keptPicture:
            @escaping @Sendable (String, String) -> PulledValues<
                BridgePersonPicture?
            > = { _, _ in fatalError("Person page reads are not installed") },
        keptSourcePicture:
            @escaping @Sendable (String, String) -> PulledValues<
                BridgeKeptSourcePicture
            > = { _, _ in fatalError("Person page reads are not installed") },
        mergeFinder:
            @escaping @Sendable (String, String)
            -> BridgeListQueries<BridgeMergeCandidate> = { _, _ in
                fatalError("Person page reads are not installed")
            },
        mergePreview:
            @escaping @Sendable (String, String) -> PulledValues<
                BridgeMergePreview?
            > = { _, _ in fatalError("Person page reads are not installed") },
        albumQueries:
            @escaping @Sendable (String, BridgePersonSectionKind)
            -> BridgeListQueries<BridgeAlbumAppearance> = { _, _ in
                fatalError("Person page reads are not installed")
            },
        memberQueries:
            @escaping @Sendable (String, BridgePersonSectionKind)
            -> BridgeListQueries<BridgePersonMember> = { _, _ in
                fatalError("Person page reads are not installed")
            },
        workQueries:
            @escaping @Sendable (String)
            -> BridgeListQueries<BridgeComposerDetailRow> = { _ in
                fatalError("Person page reads are not installed")
            }
    ) {
        self.head = head
        self.sections = sections
        self.shownText = shownText
        self.editText = editText
        self.languages = languages
        self.pictures = pictures
        self.keptPicture = keptPicture
        self.keptSourcePicture = keptSourcePicture
        self.mergeFinder = mergeFinder
        self.mergePreview = mergePreview
        self.albumQueries = albumQueries
        self.memberQueries = memberQueries
        self.workQueries = workQueries
    }

    /// The reads of `handle`.
    public convenience init(handle: any AppHandleProtocol) {
        self.init(
            head: { DetailQuery(handle.subscribePersonHead()) },
            sections: {
                PulledValues(
                    handle.subscribePersonSections(
                        artistId: $0,
                        tilesPerRow: $1
                    )
                )
            },
            shownText: {
                PulledValues(
                    try handle.subscribePersonShownText(
                        artistId: $0,
                        deviceLanguage: $1
                    )
                )
            },
            editText: { KeyedDetailQuery(handle.subscribePersonEditText()) },
            languages: {
                PulledValues(handle.subscribeLibraryLanguages())
            },
            pictures: {
                PulledValues(handle.subscribePersonPictures(artistId: $0))
            },
            keptPicture: {
                PulledValues(
                    handle.subscribePersonPicture(artistId: $0, pictureId: $1)
                )
            },
            keptSourcePicture: {
                PulledValues(
                    handle.subscribeKeptSourcePicture(
                        artistId: $0,
                        url: $1
                    )
                )
            },
            mergeFinder: Self.mergeFinder(handle),
            mergePreview: Self.mergePreview(handle),
            albumQueries: Self.albumQueries(handle),
            memberQueries: Self.memberQueries(handle),
            workQueries: Self.workQueries(handle)
        )
    }

    /// The tiles of a person's section through `handle`.
    private static func albumQueries(_ handle: any AppHandleProtocol)
        -> @Sendable (String, BridgePersonSectionKind)
        -> BridgeListQueries<BridgeAlbumAppearance>
    {
        { artistId, section in
            BridgeListQueries<BridgeAlbumAppearance>(
                handle: handle,
                list: .personSection(artistId: artistId, section: section)
            ) { rows in
                guard case .albums(let rows) = rows else {
                    preconditionFailure(
                        "a person's section delivered rows of another list"
                    )
                }
                return rows
            }
        }
    }

    /// The rows of a person's Members or Member of section through `handle`.
    private static func memberQueries(_ handle: any AppHandleProtocol)
        -> @Sendable (String, BridgePersonSectionKind)
        -> BridgeListQueries<BridgePersonMember>
    {
        { artistId, section in
            BridgeListQueries<BridgePersonMember>(
                handle: handle,
                list: .personSection(artistId: artistId, section: section)
            ) { rows in
                guard case .personMembers(let rows) = rows else {
                    preconditionFailure(
                        "a person's members delivered rows of another list"
                    )
                }
                return rows
            }
        }
    }

    /// The rows of a person's Works section through `handle`.
    private static func workQueries(_ handle: any AppHandleProtocol)
        -> @Sendable (String) -> BridgeListQueries<BridgeComposerDetailRow>
    {
        { artistId in
            BridgeListQueries<BridgeComposerDetailRow>(
                handle: handle,
                list: .personSection(artistId: artistId, section: .works)
            ) { rows in
                guard case .composerPage(let rows) = rows else {
                    preconditionFailure(
                        "a person's works delivered rows of another list"
                    )
                }
                return rows
            }
        }
    }

    /// The merge finder's reads through `handle`.
    private static func mergeFinder(_ handle: any AppHandleProtocol)
        -> @Sendable (String, String) -> BridgeListQueries<BridgeMergeCandidate>
    {
        { artistId, text in
            BridgeListQueries<BridgeMergeCandidate>(
                handle: handle,
                list: .personMerge(artistId: artistId, text: text)
            ) { rows in
                guard case .personMerge(let rows) = rows else {
                    preconditionFailure(
                        "the merge finder delivered rows of another list"
                    )
                }
                return rows
            }
        }
    }

    /// The merge preview's read through `handle`.
    private static func mergePreview(_ handle: any AppHandleProtocol)
        -> @Sendable (String, String) -> PulledValues<BridgeMergePreview?>
    {
        { first, second in
            PulledValues(
                handle.subscribeMergePreview(firstId: first, secondId: second)
            )
        }
    }
}

extension KeyedDetailQuery where Id == String, Value == BridgePersonHead {
    init(_ subscription: PersonHeadSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery
where Id == BridgePersonEditTextRequest, Value == BridgePersonEditText {
    init(_ subscription: PersonEditTextSubscription) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription) {
                KeyedDetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension BridgePersonMember: Identifiable {
    public var id: String { artistId }
}

extension BridgeMergeCandidate: Identifiable {
    public var id: String { found.artist.artistId }
}

extension BridgePersonPicture: Identifiable {
    public var id: String { pictureId }
}
