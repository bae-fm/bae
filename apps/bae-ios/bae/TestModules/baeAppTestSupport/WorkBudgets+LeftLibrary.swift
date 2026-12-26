/// The changes on another device that take what a screen shows from the
/// library, after which the screen says so.
enum LeftLibraryInteraction {
    /// The open album's page.
    case openAlbum
    /// The open person's page.
    case openPerson
    /// The open work's page.
    case openWork
    /// The whole list of a section of the person's page.
    case personUnderWholeList
    /// The person's editor, which closes over the person's page.
    case personUnderEditor
}

extension WorkBudgets {
    static let leftLibraryUnderEditorExceptions = exceptions(
        of: .leftLibrary(.personUnderEditor),
        [
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                ["IosSourceField": [.body: 6]]
            ),
            (
                "The page runs when its head read says that the person left, and again when it ends the editor’s task.",
                ["PersonPage": [.body: 2]]
            ),
        ]
    )
}
