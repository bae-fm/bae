import BaeKitViews

extension WorkBudgets {
    static let backToPlaylistsExceptions = exceptions(
        of: .backToPlaylists,
        [
            (
                "the + that replaces Back appears under the pointer and draws again as hovered",
                [
                    "BoxedIconFace": [.body: 2]
                ]
            )
        ]
    )
}
