import BaeKitViews
import WorkBudgetTable

/// Actions the person can take on a notice and on the details it opens.
enum NoticeInteraction: Hashable, Sendable {
    /// A notice's button with several targets opens its menu.
    case openChoices
    /// A notice's button with one target, such as View in library, runs it.
    case pressButton
    /// A click on a notice's button that is off runs nothing.
    case pressOffButton
    /// A line of the button's menu runs its target.
    case pickChoice
    /// Details opens the alert of the causes.
    case openDetails
    /// Copy details in the alert copies the causes.
    case copyAlertDetails
    /// OK closes the alert.
    case closeDetails
    /// Retry runs the notice's action.
    case retry
    /// Details asks what shows the notice's causes to show them.
    case askForDetails
    /// Dismiss takes the notice away.
    case dismiss
    /// A click on a notice's row asks for its details.
    case clickRow
    /// A click on Copy details in the panel of causes copies them.
    case copyCauses
    /// A screen reader presses Copy details in the panel of causes.
    case copyCausesByScreenReader
}

extension WorkBudgets {
    static let noticeExceptions: [[Exception]] = [
        detailsButtonExceptions(.openDetails),
        detailsButtonExceptions(.askForDetails),
    ]

    private static func detailsButtonExceptions(
        _ interaction: NoticeInteraction
    ) -> [Exception] {
        exceptions(
            of: .notice(interaction),
            [
                (
                    "the Details button redraws for its pressed state and release",
                    ["MacBorderlessButtonStyle.Face": [.body: 2]]
                )
            ]
        )
    }
}
