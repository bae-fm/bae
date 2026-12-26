/// The layout question totals (`layoutQuestionTotals`) of the interactions that
/// read the libraries and open one.
extension WorkBudgets {
    static let libraryOpeningLayoutQuestionTotals: [Interaction: Int] = [
        // The alert's panel of causes answers as the alert opens.
        .libraryOpening(.showListFailureDetails): 8,
        .libraryOpening(.retryStillLocked): 57,
        // The welcome gives way to the loading screen, and lays out again
        // as it comes back with the second failure.
        .libraryOpening(.retryList): 426,
        // The library's shell takes the locked screen's place whole.
        .libraryOpening(.pickOpenLibrary): 687,
        // The loading screen takes the shell's place, then the locked screen.
        .libraryOpening(.lockedSwitch): 75,
        // The loading screen takes the shell's place, then the shell comes
        // back whole, with the Activity button the failure brings.
        .libraryOpening(.failedSwitch): 803,
        // The sheet goes and the window's shell is built over the new
        // library.
        .libraryOpening(.createOverOpenOne): 810,
    ]
}
