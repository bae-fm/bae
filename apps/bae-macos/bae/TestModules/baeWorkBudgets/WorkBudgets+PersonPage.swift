import BaeKitViews

extension WorkBudgets {
    static let openMemberTurns = TurnException(
        interaction: .personPage(.openMember),
        turns: 4,
        reason:
            "the window lays out again as the member's page takes the person's place and as each of its reads answers"
    )

    static let openMemberExceptions = exceptions(
        of: .personPage(.openMember),
        [
            (
                "the back button draws as it appears and again as the person's name is read",
                [
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                ]
            ),
            (
                "the member's page draws as it appears and as its header, sections, text and column count arrive",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
            rowsTakeTheirIds,
        ]
    )

    static let goBackFromMemberTurns = TurnException(
        interaction: .personPage(.goBackFromMember),
        turns: 5,
        reason:
            "the window lays out again as the person's page takes the member's place and as each of its reads answers"
    )

    static let goBackFromMemberExceptions = exceptions(
        of: .personPage(.goBackFromMember),
        [
            (
                "the person's page draws as it appears and as its header, sections, text and column count arrive",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
            (
                "the section's rows show their places, take their ids as the list's rows arrive, and take the page's kept place",
                [
                    "KeptListRows": [.body: 3]
                ]
            ),
            (
                "the members' Discogs notice draws as its section appears and as the list's rows arrive",
                [
                    "MacMembershipDiscogsNotice": [.body: 2]
                ]
            ),
        ]
    )

    static let openLackedAlbumExceptions = exceptions(
        of: .personPage(.openLackedAlbum),
        [
            (
                "the back button draws as it appears and again as the person's name is read",
                [
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                ]
            ),
            (
                "the album's page draws as it appears and as its read answers",
                [
                    "MacLackedAlbum": [.body: 2]
                ]
            ),
        ]
    )

    static let goBackFromLackedAlbumTurns = TurnException(
        interaction: .personPage(.goBackFromLackedAlbum),
        turns: 6,
        reason:
            "the window lays out again as the person's page takes the album's place and as each of its reads answers"
    )

    static let goBackFromLackedAlbumExceptions = exceptions(
        of: .personPage(.goBackFromLackedAlbum),
        [
            (
                "the person's page draws as it appears and as its header, sections, text and column count arrive",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
            (
                "the albums' and works' sections show their places, then take their rows as each list arrives",
                [
                    "KeptListRows": [.body: 5]
                ]
            ),
        ]
    )

    static let openLackedWorkExceptions = exceptions(
        of: .personPage(.openLackedWork),
        [
            (
                "the back button draws as it appears and again as the person's name is read",
                [
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                ]
            ),
            (
                "the work's page draws as it appears and as its read answers",
                [
                    "MacLackedWork": [.body: 2]
                ]
            ),
        ]
    )

    static let goBackFromLackedWorkTurns = TurnException(
        interaction: .personPage(.goBackFromLackedWork),
        turns: 6,
        reason:
            "the window lays out again as the person's page takes the work's place and as each of its reads answers"
    )

    static let goBackFromLackedWorkExceptions = exceptions(
        of: .personPage(.goBackFromLackedWork),
        [
            (
                "the person's page draws as it appears and as its header, sections, text and column count arrive",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
            (
                "the albums' and works' sections show their places, then take their rows as each list arrives",
                [
                    "KeptListRows": [.body: 5]
                ]
            ),
        ]
    )

    /// A link on a lacked page to one of the library's works, whose page draws
    /// as it appears and as its read answers, with a back button that reads
    /// the lacked page's title.
    static let openHeldWorkFromLackedPageExceptions: [Exception] =
        ([.openHeldWorkFromLackedAlbum, .openHeldPart, .viewGainedWork]
        as [PersonPageInteraction])
        .flatMap { interaction in
            exceptions(
                of: .personPage(interaction),
                [
                    backReadsTheLackedPagesTitle,
                    (
                        "the work's page draws as it appears and as its read answers",
                        ["MacLibraryWork": [.body: 2]]
                    ),
                ]
            )
        }

    /// A link on a lacked page to another work the library lacks.
    static let openLackedWorkFromLackedPageExceptions: [Exception] =
        ([.openLackedWorkFromLackedAlbum, .openLackedPart]
        as [PersonPageInteraction])
        .flatMap { interaction in
            exceptions(
                of: .personPage(interaction),
                [
                    backReadsTheLackedPagesTitle,
                    (
                        "the work's page draws as it appears and as its read answers",
                        ["MacLackedWork": [.body: 2]]
                    ),
                ]
            )
        }

    private static let backReadsTheLackedPagesTitle:
        (reason: String, views: [String: [ViewWork: Int]]) = (
            "the back button draws as it appears and again as the lacked page's title is read",
            ["MacBackButton": [.body: 2], "MacLibraryBack": [.body: 2]]
        )

    static let viewGainedAlbumTurns = TurnException(
        interaction: .personPage(.viewGainedAlbum),
        turns: 4,
        reason:
            "the window lays out again at each step as the lacked album's page gives way to the album grid and the grid opens the album"
    )

    /// A section of a person's page lays out its preview's places before the
    /// list has delivered, so that the sections under it stand where they are.
    static let rowsTakeTheirIds:
        (reason: String, views: [String: [ViewWork: Int]]) = (
            "the section's rows show their places, then take their ids as the list's rows arrive",
            ["KeptListRows": [.body: 2]]
        )

    static let openPicturesTurns = TurnException(
        interaction: .personPage(.openPictures),
        turns: 3,
        reason:
            "the window lays out as the lightbox opens, as core's read answers with the pictures and as they decode"
    )

    static let openPicturesExceptions = exceptions(
        of: .personPage(.openPictures),
        [
            (
                "the lightbox shows its spinner, then the pictures core's read answers with",
                [
                    "MacAlbumLightbox": [.body: 2],
                    "MacLightbox": [.body: 2],
                ]
            ),
            (
                "each of the three thumbnails shows its placeholder, then its picture in the picture's shape",
                ["Artwork": [.body: 6]]
            ),
        ]
    )

    static let showSeeAllFailureDetailsExceptions = exceptions(
        of: .personPage(.showSeeAllFailureDetails),
        [
            (
                "the Details button redraws for its pressed state and release",
                [
                    "MacBorderlessButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )

    static let goBackFromSeeAllExceptions = exceptions(
        of: .personAndWorkPages(.goBackFromSeeAll),
        [
            (
                "the section reads its list again, whose rows show their places, then take their ids",
                [
                    "KeptListRows": [.body: 2]
                ]
            )
        ]
    )
}
