import BaeKitViews

extension WorkBudgets {
    static let failedDetailsExceptions =
        openDetailsWhoseReadFailsExceptions + showDetailsFailureCausesExceptions

    private static let openDetailsWhoseReadFailsExceptions = exceptions(
        of: .openDetailsWhoseReadFails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 3]
                ]
            ),
            (
                "the Details sheet shows Done alone until its read fails, and then the failure's notice",
                [
                    "MacReleaseDetails": [.body: 2],
                    "MacReleaseDetailsContainer": [.body: 2],
                ]
            ),
        ]
    )

    private static let showDetailsFailureCausesExceptions = exceptions(
        of: .showDetailsFailureCauses,
        [
            (
                "the Details button redraws for its pressed state and release",
                ["MacBorderlessButtonStyle.Face": [.body: 2]]
            )
        ]
    )
}
