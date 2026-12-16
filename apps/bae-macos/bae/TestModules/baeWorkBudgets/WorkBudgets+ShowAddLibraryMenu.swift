import BaeKitViews

extension WorkBudgets {
    static let showAddLibraryMenuExceptions = exceptions(
        of: .showAddLibraryMenu,
        [
            (
                "Add library redraws for its pressed state and release",
                [
                    "SecondaryButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )
}
