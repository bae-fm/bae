extension WorkBudgets {
    /// The taps that open a page from the page of an album or work that the
    /// library lacks, and from a held album’s details to a lacked work.
    static let tapOnLackedPageExceptions =
        openLackedWorkPageExceptions + openHeldWorkPageExceptions + openWriterExceptions

    private static let openLackedWorkPageExceptions =
        [
            LackedPageInteraction.openLackedPart,
            .openLackedWorkFromAlbum,
            .openLackedWorkFromHeldAlbum,
        ]
        .flatMap { tap in
            exceptions(
                of: .lackedPage(tap),
                [
                    (
                        "The push opens the page, and its read’s answer fills the bar’s title and the page.",
                        [
                            "DetailReadContainer": [.body: 2], "IosDetailScreen": [.body: 2],
                            "IosLackedPageScreen": [.body: 2], "IosScreen": [.body: 2],
                            "IosSwipeBack": [.body: 3],
                        ]
                    )
                ]
            )
        }

    private static let openHeldWorkPageExceptions =
        [
            LackedPageInteraction.openHeldPart,
            .openHeldWork,
            .openHeldWorkFromAlbum,
        ]
        .flatMap { tap in
            exceptions(
                of: .lackedPage(tap),
                [
                    (
                        "The push creates the work page and the head and parts answers update its title and rows.",
                        [
                            "WorkPageContent": [.body: 2], "IosNavBar": [.body: 2],
                            "IosSwipeBack": [.body: 3],
                        ]
                    )
                ]
            )
        }

    private static let openWriterExceptions = exceptions(
        of: .lackedPage(.openWriter),
        [
            (
                "The person’s head, text and sections reads each update their containers when their answers arrive.",
                ["DetailReadContainer": [.body: 2], "LiveReadContainer": [.body: 5]]
            ),
            (
                "The push installs the new screen and gesture, and the person head and section answers update the destination and its bar.",
                [
                    "IosDetailScreen": [.body: 2], "IosNavBar": [.body: 2], "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "The person page builds its header and adds sections as the head, text and section reads answer.",
                ["IosPersonPage": [.body: 3], "PersonPage": [.body: 2]]
            ),
        ]
    )
}
