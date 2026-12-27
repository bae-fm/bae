import Darwin

/// The process of a test that checks that code stops at a failed precondition.
///
/// A process that ends by the trap's signal makes macOS write a crash report.
/// An iPhone UI test on the same Mac takes each crash report of a process named
/// `bae` for a crash of its own app, and the Mac app's tests run in a `bae`
/// too. So the process ends itself with `exitCode` at the trap, once Swift has
/// written the precondition's message.
enum StoppedProcess {
    static var exitCode: Int32 { 86 }

    /// Ends this process with `exitCode` when it stops at a precondition.
    static func exitAtTrap() {
        signal(SIGTRAP) { _ in _exit(StoppedProcess.exitCode) }
    }
}
