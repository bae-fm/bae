import BaeKitViews

extension WorkBudgets {
    static let activityExceptions: [[Exception]] = [
        exceptions(
            of: .activity(.openWithProblems),
            [
                (
                    "the panel's scroll view takes its content's measured height once its rows lay out, and the Activity button draws its hover fill as the pointer moves onto it",
                    [
                        "ContentSizedScrollView": [.body: 2],
                        "IconHoverButtonStyle.Hovering": [.body: 2],
                    ]
                )
            ]
        ),
        exceptions(
            of: .activity(.dismissProblem),
            [
                (
                    "the panel's scroll view takes its content's new height once the problem leaves",
                    ["ContentSizedScrollView": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .activity(.pressPause),
            [
                (
                    "the line's button draws its pressed state and then its release",
                    ["BoxedIconFace": [.body: 2]]
                )
            ]
        ),
    ]
}
