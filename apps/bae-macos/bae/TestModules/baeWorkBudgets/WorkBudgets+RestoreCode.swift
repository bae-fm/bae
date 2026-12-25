/// Actions the person can take on a restore code and on a code to scan.
enum RestoreCodeInteraction: Hashable, Sendable {
    /// Copy copies the whole restore code, which stays masked.
    case copy
    /// Print hands the whole restore code to printing.
    case print
    /// Copy code under a QR code copies the code to type.
    case copyScanCode
}
