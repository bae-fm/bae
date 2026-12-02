import Foundation

extension PersonHeadSubscription: PulledSubscription {}
extension PersonSectionsSubscription: PulledSubscription {}
extension PersonShownTextSubscription: PulledSubscription {}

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

/// The reads of a person's page: the header, the sections it has with their
/// counts, the bio and links it shows, and the rows of each section. Each is a
/// live read of its own.
public struct PersonReads: Sendable {
    /// The page's header, pointed at each person the page shows in place.
    public let head: @Sendable () -> DetailQuery<BridgePersonHead>
    /// The sections the page of the person `artistId` has, for a page that
    /// fits `tilesPerRow` tiles in a row.
    public let sections:
        @Sendable (_ artistId: String, _ tilesPerRow: UInt64)
            -> PulledValues<BridgePersonSections>
    /// The bio and links the page of the person `artistId` shows on a device
    /// set to the language `deviceLanguage`, a language tag. Fails for a tag
    /// that is no language.
    public let shownText:
        @Sendable (_ artistId: String, _ deviceLanguage: String) throws
            -> PulledValues<BridgePersonShownText>
    /// The albums of the section `kind` of the page of `artistId`: its albums
    /// or the albums of one role.
    public let albums:
        @Sendable (_ artistId: String, _ kind: BridgePersonSectionKind)
            -> BridgeListQueries<BridgeAlbumAppearance>
    /// The people of the section `kind`, Members or Member of, of the page of
    /// `artistId`.
    public let members:
        @Sendable (_ artistId: String, _ kind: BridgePersonSectionKind)
            -> BridgeListQueries<BridgePersonMember>
    /// The works section of the page of `artistId`, each work with its parts.
    public let works:
        @Sendable (_ artistId: String) -> BridgeListQueries<
            BridgeComposerDetailRow
        >

    public init(
        head: @escaping @Sendable () -> DetailQuery<BridgePersonHead> = {
            fatalError("Library person head is not installed")
        },
        sections:
            @escaping @Sendable (String, UInt64) -> PulledValues<
                BridgePersonSections
            > = {
                _,
                _ in
                fatalError("Library person sections are not installed")
            },
        shownText:
            @escaping @Sendable (String, String) throws -> PulledValues<
                BridgePersonShownText
            > = {
                _,
                _ in
                fatalError("Library person shown text is not installed")
            },
        albums:
            @escaping @Sendable (String, BridgePersonSectionKind)
            -> BridgeListQueries<BridgeAlbumAppearance> = { _, _ in
                fatalError("Library person albums are not installed")
            },
        members:
            @escaping @Sendable (String, BridgePersonSectionKind)
            -> BridgeListQueries<BridgePersonMember> = { _, _ in
                fatalError("Library person members are not installed")
            },
        works:
            @escaping @Sendable (String) -> BridgeListQueries<
                BridgeComposerDetailRow
            > = { _ in
                fatalError("Library person works are not installed")
            }
    ) {
        self.head = head
        self.sections = sections
        self.shownText = shownText
        self.albums = albums
        self.members = members
        self.works = works
    }

    /// The reads of a person's page through `handle`.
    public init(handle: any AppHandleProtocol) {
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
            albums: { artistId, kind in
                BridgeListQueries(
                    handle: handle,
                    list: .personSection(artistId: artistId, section: kind)
                ) { rows in
                    guard case .albums(let albums) = rows else {
                        preconditionFailure(
                            "a person's albums section delivered other rows"
                        )
                    }
                    return albums
                }
            },
            members: { artistId, kind in
                BridgeListQueries(
                    handle: handle,
                    list: .personSection(artistId: artistId, section: kind)
                ) { rows in
                    guard case .personMembers(let members) = rows else {
                        preconditionFailure(
                            "a person's members section delivered other rows"
                        )
                    }
                    return members
                }
            },
            works: { artistId in
                BridgeListQueries(
                    handle: handle,
                    list: .personSection(artistId: artistId, section: .works)
                ) { rows in
                    guard case .composerPage(let works) = rows else {
                        preconditionFailure(
                            "a person's works section delivered other rows"
                        )
                    }
                    return works
                }
            }
        )
    }
}
