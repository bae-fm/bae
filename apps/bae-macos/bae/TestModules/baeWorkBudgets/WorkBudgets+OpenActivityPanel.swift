import BaeKitViews

extension WorkBudgets {
    static let openActivityPanelExceptions = exceptions(
        of: .openActivityPanel,
        [
            (
                "the panel's scroll view takes its content's measured height once its rows lay out, and the Activity button draws its hover fill as the pointer moves onto it",
                [
                    "ContentSizedScrollView": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                ]
            )
        ]
    )
}
