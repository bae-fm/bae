/// What the person does in the import pane's search form.
enum SearchFormInteraction: Hashable, Sendable {
    /// A screen reader sets the album field's value.
    case setAlbumByScreenReader
    /// A typed letter that the field completes from a suggestion.
    case completeTypedText
    /// A press on Search while the open fields are empty.
    case pressSearchWithNothing
    /// The Barcode tab shows the barcode's field.
    case openBarcodeSearch
    /// Return in an empty field.
    case returnWithNothing
    /// Tab moves from Artist to Album.
    case tabToAlbum
}
