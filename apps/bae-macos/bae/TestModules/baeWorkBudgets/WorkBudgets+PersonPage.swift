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
        ]
    )

    static let showSeeAllFailureDetailsExceptions = exceptions(
        of: .personPage(.showSeeAllFailureDetails),
        [
            (
                "Details runs its body again as its alert opens over the window",
                [
                    "MacBorderlessButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )
}
