extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of pictures:
    /// the lightbox, the cover sheet and the browsing of images.
    static let pictureLayoutQuestionTotals: [Interaction: Int] = [
        // The zoomed picture is an AppKit view, so moving it asks SwiftUI
        // nothing.
        .picture(.dragZoomedPicture): 0,
        .picture(.scrollZoomedPicture): 0,
        .picture(.dragBesideZoomedPicture): 0,
        .picture(.dragArrowOverZoomedPicture): 0,
        // The stage's spinner shows while the picture that was asked for
        // again, or the next one, is on its way. A change from the picture
        // or the notice to the spinner also lays out the stage's image.
        .lightbox(.retryZoom): 4,
        .lightbox(.clickForwardArrow): 12,
        .lightbox(.pressForwardArrowKey): 12,
        .lightbox(.retryLoad): 12,
        .lightbox(.showNextAfterZoom): 12,
        .lightbox(.clickPicture): 0,
        .lightbox(.clickDiscogsNotice): 0,
        .lightbox(.clickBesidePicture): 0,
        .lightbox(.clickBesideThumbnails): 0,
        .lightbox(.pressEscape): 0,
        .lightbox(.clickClose): 0,
        .lightbox(.pressSpace): 0,
        // A resized window lays out the stage and the caption again.
        .lightbox(.resizeWindow): 14,
        // The picture gives way to the notice that says why, all of it new.
        .lightbox(.failAtANewSize): 54,
        .lightbox(.resizeZoomedWindow): 14,
        .lightbox(.zoomAndDragUnreadPicture): 0,
        .lightbox(.zoomBeforeTiles): 0,
        .lightbox(.zoomToUnreadableScreen): 0,
        .lightbox(.zoomAndDragBeforeSize): 0,
        .lightbox(.pinchBeforeSize): 0,
        .coverSheet(.pressTwoTiles): 0,
        .coverSheet(.saveWithReturn): 10,
        .coverSheet(.browseWithArrow): 0,
        .coverSheet(.closeDuringLookup): 0,
        .coverSheet(.goRoundWithArrow): 0,
        .coverSheet(.clickStepThatIsOff): 0,
        // A spinner answers once as the list scrolls.
        .coverSheet(.scrollPictures): 1,
        .coverSheet(.pressSpaceWithoutPictures): 0,
        // The lightbox, its caption and its spinner lay out, and then the
        // picture lays out in the spinner's place.
        .coverSheet(.openLightboxWithSpace): 21,
        .coverSheet(.closeEmptiedLightbox): 0,
        .coverSheet(.closeReturnedLightbox): 0,
        .coverSheet(.doubleClickTileThatIsOff): 0,
        .coverSheet(.clickDiscogsNotice): 0,
        .picture(.browseImages): 28,
    ]
}
