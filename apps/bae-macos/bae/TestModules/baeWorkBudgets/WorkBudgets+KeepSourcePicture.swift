import BaeKitViews

extension WorkBudgets {
    static let keepSourcePictureTurns = TurnException(
        interaction: .personPictures(.keepSourcePicture),
        turns: 5,
        reason:
            "the window lays out again at each step as the copy joins the kept pictures and Keep turns into Kept"
    )
}
