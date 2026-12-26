/// What the person does in the Add library sheet, and with the File menu's
/// Enter Code….
enum AddLibraryInteraction: Hashable, Sendable {
    /// Escape closes the sheet over the open library.
    case cancelSheet
    /// File ▸ Enter Code… over an open library opens the sheet at Enter code.
    case openCodeEntryOverLibrary
    /// File ▸ Enter Code… with no library open shows Enter code.
    case openCodeEntryFromMenu
    case openCodeEntryWithWindowClosed
    /// Create in the sheet makes a library, which opens in place of the open
    /// one.
    case createFromSheet
    /// The ⋯ button of the open library's row in the sheet opens its menu.
    case openLibraryMenuInSheet
}
