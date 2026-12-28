import BaeKit
import BaeKitStore
import Foundation

extension PersonHeadSubscription: PulledSubscription {}
extension PersonSectionsSubscription: PulledSubscription {}
extension PersonListingSubscription: PulledSubscription {}
extension PersonListingViewSubscription: PulledSubscription {}
extension PersonShownTextSubscription: PulledSubscription {}

extension KeyedDetailQuery where Id == String, Value == BridgePersonHead {
    init(_ subscription: PersonHeadSubscription, unanswered: UnansweredCount?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

/// The reads of a person's page: the header, the sections it has with their
/// counts, the bio and links it shows, and the rows of each section. Each is a
/// live read of its own. The page also says that it is open.
public struct PersonReads: Sendable {
    /// Says that the page of the person `personId` is open while the returned
    /// value is kept, so that core downloads the data the library lacks of
    /// them.
    public let openPage: @Sendable (_ personId: String) -> any Sendable
    /// The page's header, pointed at each person the page shows in place.
    public let head: @Sendable () -> DetailQuery<BridgePersonHead>
    /// The sections the page of the person `personId` has, for a page that
    /// lays its albums out as `albumLayout`.
    public let sections:
        @Sendable (_ personId: String, _ albumLayout: BridgeAlbumLayout)
            -> PulledValues<BridgePersonSections>
    /// The sections the page of the person `personId` lists, each counting
    /// what the catalogs list beyond the library's, and whether each of those
    /// lists is saved whole, for a page that lays its albums out as
    /// `albumLayout`.
    public let listing:
        @Sendable (_ personId: String, _ albumLayout: BridgeAlbumLayout)
            -> PulledValues<BridgePersonListing>
    /// The albums of one section's list on the page of `personId`: the
    /// library's, then what the catalogs list beyond them.
    public let listedAlbums:
        @Sendable (_ personId: String, _ section: BridgeCataloguedSection)
            -> BridgeListQueries<BridgeListedAlbum>
    /// The rows of the *Works* list on the page of `personId`: the library's,
    /// then what the catalogs list beyond them.
    public let listedWorks:
        @Sendable (_ personId: String) -> BridgeListQueries<BridgeListedWork>
    /// The bio and links the page of the person `personId` shows on a device
    /// set to the language `deviceLanguage`, a language tag. Fails for a tag
    /// that is no language.
    public let shownText:
        @Sendable (_ personId: String, _ deviceLanguage: String) throws
            -> PulledValues<BridgePersonShownText>
    /// The albums of the section `kind` of the page of `personId`: its albums
    /// or the albums of one role.
    public let albums:
        @Sendable (_ personId: String, _ kind: BridgePersonSectionKind)
            -> BridgeListQueries<BridgeAlbumAppearance>
    /// The people of the section `kind`, Members or Member of, of the page of
    /// `personId`.
    public let members:
        @Sendable (_ personId: String, _ kind: BridgePersonSectionKind)
            -> BridgeListQueries<BridgePersonMember>
    /// The works section of the page of `personId`, each work with its parts.
    public let works:
        @Sendable (_ personId: String) -> BridgeListQueries<BridgePersonWork>

    public init(
        openPage: @escaping @Sendable (String) -> any Sendable = { _ in
            fatalError("Library person page is not installed")
        },
        head: @escaping @Sendable () -> DetailQuery<BridgePersonHead> = {
            fatalError("Library person head is not installed")
        },
        sections:
            @escaping @Sendable (String, BridgeAlbumLayout) -> PulledValues<
                BridgePersonSections
            > = {
                _,
                _ in
                fatalError("Library person sections are not installed")
            },
        listing:
            @escaping @Sendable (String, BridgeAlbumLayout) -> PulledValues<
                BridgePersonListing
            > = {
                _,
                _ in
                fatalError("Library person listing is not installed")
            },
        listedAlbums:
            @escaping @Sendable (String, BridgeCataloguedSection)
            -> BridgeListQueries<BridgeListedAlbum> = { _, _ in
                fatalError("Library person listed albums are not installed")
            },
        listedWorks:
            @escaping @Sendable (String)
            -> BridgeListQueries<BridgeListedWork> = { _ in
                fatalError("Library person listed works are not installed")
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
            @escaping @Sendable (String) -> BridgeListQueries<BridgePersonWork> =
            {
                _ in
                fatalError("Library person works are not installed")
            }
    ) {
        self.openPage = openPage
        self.head = head
        self.sections = sections
        self.listing = listing
        self.listedAlbums = listedAlbums
        self.listedWorks = listedWorks
        self.shownText = shownText
        self.albums = albums
        self.members = members
        self.works = works
    }

    /// The reads of a person's page through `handle`.
    public init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    ) {
        self.init(
            openPage: { handle.people().openPersonPage(personId: $0) },
            head: {
                DetailQuery(
                    handle.people().subscribePersonHead(),
                    unanswered: unanswered
                )
            },
            sections: {
                PulledValues(
                    handle.people()
                        .subscribePersonSections(
                            personId: $0,
                            albumLayout: $1
                        ),
                    unanswered: unanswered
                )
            },
            listing: Self.listing(handle: handle, unanswered: unanswered),
            listedAlbums: Self.listedAlbums(
                handle: handle,
                unanswered: unanswered,
                bugReporter: bugReporter
            ),
            listedWorks: Self.listedWorks(
                handle: handle,
                unanswered: unanswered,
                bugReporter: bugReporter
            ),
            shownText: {
                PulledValues(
                    try handle.people()
                        .subscribePersonShownText(
                            personId: $0,
                            deviceLanguage: $1
                        ),
                    unanswered: unanswered
                )
            },
            albums: Self.albums(
                handle: handle,
                unanswered: unanswered,
                bugReporter: bugReporter
            ),
            members: Self.members(
                handle: handle,
                unanswered: unanswered,
                bugReporter: bugReporter
            ),
            works: Self.works(
                handle: handle,
                unanswered: unanswered,
                bugReporter: bugReporter
            )
        )
    }
}

/// The reads of a person's page that each have a builder of their own.
extension PersonReads {
    private static func listing(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    )
        -> @Sendable (String, BridgeAlbumLayout)
        -> PulledValues<BridgePersonListing>
    {
        { personId, albumLayout in
            PulledValues(
                handle.people()
                    .subscribePersonListing(
                        personId: personId,
                        albumLayout: albumLayout
                    ),
                unanswered: unanswered
            )
        }
    }

    private static func listedAlbums(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    )
        -> @Sendable (String, BridgeCataloguedSection)
        -> BridgeListQueries<BridgeListedAlbum>
    {
        { personId, section in
            BridgeListQueries(
                listing: section,
                of: personId,
                people: handle.people(),
                unanswered: unanswered,
                bugReporter: bugReporter
            ) { rows in
                guard case .albums(let albums, _, _) = rows else { return nil }
                return albums
            }
        }
    }

    private static func listedWorks(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    ) -> @Sendable (String) -> BridgeListQueries<BridgeListedWork> {
        { personId in
            BridgeListQueries(
                listing: .works,
                of: personId,
                people: handle.people(),
                unanswered: unanswered,
                bugReporter: bugReporter
            ) { rows in
                guard case .works(let works, _) = rows else { return nil }
                return works
            }
        }
    }

    private static func albums(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    )
        -> @Sendable (String, BridgePersonSectionKind)
        -> BridgeListQueries<BridgeAlbumAppearance>
    {
        { personId, kind in
            BridgeListQueries(
                people: handle.people(),
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .personSection(personId: personId, section: kind)
            ) { rows in
                guard case .albums(let albums, _) = rows else { return nil }
                return albums
            }
        }
    }

    private static func members(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    )
        -> @Sendable (String, BridgePersonSectionKind)
        -> BridgeListQueries<BridgePersonMember>
    {
        { personId, kind in
            BridgeListQueries(
                people: handle.people(),
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .personSection(personId: personId, section: kind)
            ) { rows in
                guard case .personMembers(let members, _, _) = rows else {
                    return nil
                }
                return members
            }
        }
    }

    private static func works(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    ) -> @Sendable (String) -> BridgeListQueries<BridgePersonWork> {
        { personId in
            BridgeListQueries(
                people: handle.people(),
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .personSection(personId: personId, section: .works)
            ) { rows in
                guard case .personWorks(let works, _) = rows else { return nil }
                return works
            }
        }
    }
}
