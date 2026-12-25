/// Actions the person can take on the card of several selected folders.
enum ImportBulkInteraction: Hashable, Sendable {
    /// A click on a row runs its action.
    case pressRow
    /// A click on a row that is off does nothing.
    case pressRowThatIsOff
    /// A click on the Import row's destination opens its menu.
    case openDestinationMenu
    /// A line of the destination's menu picks where the import goes.
    case pickDestination
    /// Presses on a row and the destination while an action runs do nothing.
    case pressWhileRunning
    /// Cancel ends the running action.
    case cancel
}
