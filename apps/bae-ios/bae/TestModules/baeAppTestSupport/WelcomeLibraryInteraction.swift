/// An interaction with a library's row on the welcome, which one interaction
/// test performs.
enum WelcomeLibraryInteraction: Hashable {
    /// Choosing Details… in the row's menu opens the library's details.
    case openDetails
    /// Choosing Remove… in the row's menu asks whether to remove the library.
    case askToRemove
    /// A tap on Remove in the question removes the library from this iPhone.
    case remove
}
