/// What the person does in the Library's heading and lists, and on the
/// question before an album is deleted.
enum LibraryBrowseInteraction: Hashable, Sendable {
    /// Back in the Library's heading closes the page over two others.
    case goBackInTheHeadingToAPage
    /// Cancel on the question before an album is deleted.
    case cancelAlbumDelete
    /// A click on a library row opens what it names.
    case openRow
    /// A click on the words of a row that ends in Remove does nothing.
    case pressRowWords
    /// Remove at the end of a library row.
    case removeRow
}
