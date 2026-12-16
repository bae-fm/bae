extension WorkBudgets {
    static let openPersonPicturesTurns = TurnException(
        interaction: .openPersonPictures,
        turns: 6,
        reason:
            "The pictures sheet opens, then shows kept pictures, source sections and fetched images as each answer arrives."
    )

    static let openPersonPicturesExceptions = exceptions(
        of: .openPersonPictures,
        [
            (
                "The section view first shows its spinner, then draws kept and source pictures when their separate reads answer.",
                ["IosPictureSections": [.body: 3]]
            ),
            (
                "The source picture shows a spinner as its bytes load and replaces the spinner when the image decodes.",
                ["IosRemotePicture": [.body: 2]]
            ),
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSegmentedControl": [.body: 2], "IosSourceField": [.body: 6],
                    "IosTextField": [.body: 2],
                ]
            ),
            (
                "The pictures sheet opens, then shows kept pictures, source sections and fetched images as each answer arrives.",
                ["IosSheet": [.body: 2]]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 2]]
            ),
        ]
    )
}
