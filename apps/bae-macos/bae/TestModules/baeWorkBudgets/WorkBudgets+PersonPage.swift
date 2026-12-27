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

    /// A section of a person's page lays out its preview's places before the
    /// list has delivered, so that the sections under it stand where they are.
    static let rowsTakeTheirIds:
        (reason: String, views: [String: [ViewWork: Int]]) = (
            "the section's rows show their places, then take their ids as the list's rows arrive",
            ["KeptListRows": [.body: 2]]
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
