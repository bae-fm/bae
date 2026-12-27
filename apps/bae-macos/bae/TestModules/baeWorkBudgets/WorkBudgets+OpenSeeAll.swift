import BaeKitViews

extension WorkBudgets {
    static let openSeeAllExceptions = exceptions(
        of: .personAndWorkPages(.openSeeAll),
        [
            (
                "the back button draws as it appears and again as the person's name is read",
                [
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                ]
            )
        ]
    )
}
