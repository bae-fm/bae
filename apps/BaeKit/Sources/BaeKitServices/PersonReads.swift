import BaeKit
import BaeKitStore
import Foundation

extension PersonHeadSubscription: PulledSubscription {}
extension PersonSectionsSubscription: PulledSubscription {}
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
    /// fits `tilesPerRow` tiles in a row.
    public let sections:
        @Sendable (_ personId: String, _ tilesPerRow: UInt64)
            -> PulledValues<BridgePersonSections>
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
            @escaping @Sendable (String) -> BridgeListQueries<BridgePersonWork> =
            {
                _ in
                fatalError("Library person works are not installed")
            }
    ) {
        self.openPage = openPage
        self.head = head
        self.sections = sections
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
                            tilesPerRow: $1
                        ),
                    unanswered: unanswered
                )
            },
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
