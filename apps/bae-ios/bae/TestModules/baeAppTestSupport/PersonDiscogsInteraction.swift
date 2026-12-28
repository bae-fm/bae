/// An interaction with Discogs' data on a person's page and its sheets, which
/// one interaction test performs.
enum PersonDiscogsInteraction: Hashable {
    /// Tapping the Discogs data notice in the page's head opens its page.
    case openHeadNotice
    /// Tapping the notice on the person's pictures opens its page.
    case openPicturesNotice
    /// Tapping the notice under a band's members opens its page.
    case openMembersNotice
    /// Tapping the notice under a section of albums opens its page.
    case openAlbumsNotice
    /// Tapping the notice after the person editor's fields opens its page.
    case openEditorNotice
    /// Tapping the notice that ends a field's source menu opens its page.
    case openSourceMenuNotice
    /// Tapping the notice under the Link sheet's matches opens Discogs'
    /// search page.
    case openLinkSheetNotice
    /// Choosing Link Discogs shows that the phone needs a key.
    case openSearchWithNoKey
}
