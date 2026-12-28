/// Actions the person can take in the person editor and its Link sheet.
enum PersonEditorInteraction: Hashable, Sendable {
    /// A click on Remove beside an other name takes the name away.
    case removeOtherName
    /// A click on Add picture… in the editor asks for a file, which joins the
    /// kept pictures.
    case addPictureFromEditor
    /// Remove in a kept picture's menu takes the picture away.
    case removePictureFromEditor
    /// Use as main in a kept picture's menu makes it the main picture.
    case useMainPictureFromEditor
    /// A click on a linked record opens its catalog page.
    case openLinkedRecord
    /// Return in the Link sheet's name field searches for the name again.
    case searchLinkAgain
    /// A click on Link links the picked artist and closes the sheet.
    case linkRecord
    /// A click on Link that core refuses shows why over the sheet.
    case refuseLink
    /// A press on a field's Source pop-up opens its menu, which lists the
    /// sources.
    case openSourceMenu
    /// A source picked in the menu fills the field.
    case pickSource
    /// A click on another language shows that language's texts.
    case changeEditLanguage
    /// A click on another language, then a press on the bio's Source pop-up
    /// before that language's texts arrive: the open menu lists the sources
    /// of the language that arrives.
    case openSourceMenuBeforeLanguage
    /// The open source menu gets the line that says MusicBrainz is busy, as
    /// its sources answer that it keeps them waiting.
    case showSourceMenuBusy
    /// The line leaves the open source menu as MusicBrainz takes the calls
    /// again.
    case hideSourceMenuBusy
    /// The Link sheet's search says that MusicBrainz is busy, in place of
    /// its spinner.
    case showLinkSearchBusy
    /// The spinner takes the line's place as MusicBrainz takes the calls.
    case hideLinkSearchBusy
    /// The line that says MusicBrainz is busy comes under the found artists,
    /// as the link waits on it.
    case showLinkBusy
    /// The line leaves as MusicBrainz takes the link's calls.
    case hideLinkBusy
    /// A click on Save that core refuses shows why over the editor.
    case refusePersonSave
    /// A click on the notice about Discogs' data after the fields opens the
    /// person's Discogs page.
    case openFieldsDiscogsNotice
    /// A press on the notice that ends a source menu opens the person's
    /// Discogs page.
    case openMenuDiscogsNotice
    /// A click on the notice under the Link sheet's matches opens Discogs'
    /// search page.
    case openLinkDiscogsNotice
}
