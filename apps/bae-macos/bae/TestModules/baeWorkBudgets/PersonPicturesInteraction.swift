/// Actions the person can take to open a person's pictures sheet and in it.
enum PersonPicturesInteraction: Hashable, Sendable {
    /// A click on Browse sources… in the person editor opens the pictures.
    case browsePersonSources
    /// The line that names the sources still asked says that MusicBrainz is
    /// busy, as it keeps them waiting.
    case showPicturesBusy
    /// The line names the sources again as MusicBrainz takes the calls.
    case hidePicturesBusy
    /// A click on a kept picture in the pictures sheet picks it.
    case pickKeptPicture
    /// A click on a source's picture in the pictures sheet picks it.
    case pickSourcePicture
    /// A click on another source's picture in the pictures sheet picks it in
    /// place of the picked one.
    case pickAnotherSourcePicture
    /// A click on Add picture… in the pictures sheet asks for a file, which
    /// joins the kept pictures.
    case addPersonPicture
    /// A click on Keep in the pictures sheet copies the source's picture into
    /// the library.
    case keepSourcePicture
    /// A click on Remove in the pictures sheet removes the kept picture.
    case removePersonPicture
    /// A click on Use as main in the pictures sheet makes the kept picture the
    /// person's main picture.
    case useMainPersonPicture
    /// A click on the notice about Discogs' data opens the page with the data.
    case openDiscogsNotice
    /// A click on Done in the pictures sheet closes it.
    case closePersonPictures
}
