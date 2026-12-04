extension ShotScene {
    /// Every iOS scene, one for each board it is shot for.
    static let all: [ShotScene] =
        componentScenes + libraryScenes + libraryPageScenes + settingsScenes + welcomeScenes
        + albumScenes + galleryScenes + playlistsScenes + searchScenes + syncScenes + playbackScenes
        + historyScenes + peopleScenes + personEditScenes + personPicturesScenes
}
