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
