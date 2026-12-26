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
    /// A click on Save that core refuses shows why over the editor.
    case refusePersonSave
}
