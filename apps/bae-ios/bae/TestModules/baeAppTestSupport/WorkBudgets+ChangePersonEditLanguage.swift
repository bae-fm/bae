extension WorkBudgets {
    static let changePersonEditLanguageExceptions = exceptions(
        of: .changePersonEditLanguage,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 2]]
            ),
            (
                "Changing the language moves the text read and rebuilds the editor when translated values arrive.",
                [
                    "IosButton": [.body: 6], "IosEditForm": [.body: 2],
                    "IosEditSection": [.body: 2], "IosKeptPictures": [.body: 2],
                    "IosLinkedRecords": [.body: 2], "IosOtherNames": [.body: 2],
                    "IosSegmentedControl": [.body: 2],
                    "IosSheet": [.body: 2],
                    "IosSourceField": [.body: 9], "IosTextField": [.body: 3],
                ]
            ),
        ]
    )
}
