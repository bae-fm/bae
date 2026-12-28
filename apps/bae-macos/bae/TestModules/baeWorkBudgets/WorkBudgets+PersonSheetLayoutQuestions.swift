/// The questions of the sheets a person's page opens: the editor, the
/// pictures, the catalog's artists and Merge.
extension WorkBudgets {
    static let personSheetLayoutQuestionTotals: [Interaction: Int] = [
        // The sheet lays out as it attaches and as the person's head and
        // texts answer. Save's own view asks 9 of the questions.
        .personSheet(.editPerson): 400,
        .personSheet(.cancelPersonEdit): 0,
        .personSheet(.addOtherName): 39,
        .personSheet(.savePerson): 0,
        // The sheet lays out whole in each of its turns, as it attaches
        // and as the kept pictures and the sources answer. The sources'
        // answer adds a source's section and the line with a spinner for the
        // source still asked, which take a turn of their own. Each layout asks
        // the header's two buttons about 27 size questions as the stacks
        // around them measure their flexibility, and each button asks its
        // face for its alignment guides. MacPictureViewer is a view around the
        // picked picture, which the stacks measure too.
        .personPictures(.browsePersonSources): 551,
        // The sheet lays out again as the line under the pictures says
        // that MusicBrainz is busy, and names the sources again without a
        // layout.
        .personPictures(.showPicturesBusy): 74,
        .personPictures(.hidePicturesBusy): 0,
        // The tile's ring moves and the viewer shows the picked picture with
        // its actions, whose buttons answer most of the questions.
        .personPictures(.pickKeptPicture): 166,
        .personPictures(.pickSourcePicture): 105,
        // The last pick's picture and actions keep their places.
        .personPictures(.pickAnotherSourcePicture): 0,
        // The added picture's tile and its chip lay out.
        .personPictures(.addPersonPicture): 85,
        // Keep turns into Kept, and the copy's tile joins the kept ones.
        .personPictures(.keepSourcePicture): 194,
        // The kept tiles move up and the viewer empties.
        .personPictures(.removePersonPicture): 50,
        // The Main chip moves to the other tile's picture.
        .personPictures(.useMainPersonPicture): 3,
        // The sheet leaves without laying out.
        .personPictures(.openDiscogsNotice): 0,
        .personEditor(.openFieldsDiscogsNotice): 0,
        .personEditor(.openMenuDiscogsNotice): 0,
        .personEditor(.openLinkDiscogsNotice): 0,
        .personPictures(.closePersonPictures): 0,
        // The search field and the sheet's two buttons answer most of the
        // questions, in the three turns in which the sheet attaches and the
        // catalog's artists answer.
        .personSheet(.openLinkCatalogSheet): 857,
        // 8 of the questions are the preview reader's stack around the
        // finder.
        .personSheet(.openMergeSheet): 287,
        // The found list shrinks to the one person the text finds, so the
        // sheet lays out again, inside the preview reader's stack.
        .personSheet(.findMergePerson): 111,
        // The found people's list takes the failure's place and lays out,
        // inside the preview reader's stack.
        .personSheet(.retryMergeFind): 95,
        // The pick changes no view's size or place.
        .personSheet(.pickMergePerson): 0,
        // MacRadioRows counts each of the two names' rows beside the row's
        // own views.
        .personSheet(.previewMerge): 214,
        .personSheet(.mergePerson): 0,
        .personSheet(.pickKeptName): 0,
        .personSheet(.cancelMergeQuestion): 0,
    ]
}
