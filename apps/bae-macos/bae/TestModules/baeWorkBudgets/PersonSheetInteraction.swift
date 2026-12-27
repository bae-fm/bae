/// What the person does in the person editor and the merge sheet.
enum PersonSheetInteraction: Hashable, Sendable {
    /// Edit… in a person page's menu opens the editor.
    case editPerson
    /// A click on Cancel in the person editor closes it.
    case cancelPersonEdit
    /// A click on + Add in the editor's Other names adds the typed name.
    case addOtherName
    /// A click on Save in the person editor writes the changes and closes it.
    case savePerson
    /// A click on Link <catalog>… in the person editor opens the catalog's
    /// artists.
    case openLinkCatalogSheet
    /// Merge… in a person page's menu opens the sheet that finds the other
    /// person.
    case openMergeSheet
    /// Typing in the merge sheet's field lists the people it finds.
    case findMergePerson
    /// Retry under the merge sheet's failed search runs the search again.
    case retryMergeFind
    /// A click on a found person in the merge sheet picks them.
    case pickMergePerson
    /// A click on Merge… in the merge sheet shows both people and the page
    /// they become.
    case previewMerge
    /// A click on Merge in the merge sheet merges the two people.
    case mergePerson
    /// A click on the other person's name under the merge sheet's question
    /// gives the merged page that name.
    case pickKeptName
    /// A click on Cancel under the merge sheet's question closes the sheet.
    case cancelMergeQuestion
}
