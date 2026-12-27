import BaeKitViews

extension WorkBudgets {
    static let failedDetailsExceptions =
        openDetailsWhoseReadFailsExceptions + showDetailsFailureCausesExceptions
        + showPinFailureDetailsExceptions

    private static let openDetailsWhoseReadFailsExceptions = exceptions(
        of: .details(.openWhoseReadFails),
        [
            (
                "the Details sheet shows Done alone until its read fails, and then the failure's notice",
                [
                    "MacReleaseDetails": [.body: 2],
                    "MacReleaseDetailsContainer": [.body: 2],
                ]
            )
        ]
    )

    private static let showDetailsFailureCausesExceptions = exceptions(
        of: .details(.showFailureCauses),
        [
            (
                "the Details button redraws for its pressed state and release",
                ["MacBorderlessButtonStyle.Face": [.body: 2]]
            )
        ]
    )

    private static let showPinFailureDetailsExceptions = exceptions(
        of: .storageAction(.showPinFailureDetails),
        [
            (
                "the Details button redraws for its pressed state and release",
                ["MacBorderlessButtonStyle.Face": [.body: 2]]
            )
        ]
    )
}
