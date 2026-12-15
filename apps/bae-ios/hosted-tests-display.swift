// Adds a virtual display beside the Mac's own displays for a run of the iOS
// hosted tests in the iPhone app on this Mac (apps/bae-ios/test.sh), prints its
// display ID, and keeps it until its input closes: the app moves its window
// onto the display (baeAppTests' MacTestDisplay), so the run never shows on
// the person's displays. The iPhone app's sandbox refuses CoreGraphics'
// virtual display service, so this separate program adds the display.
//
// The display is the shots harness's `ShotDisplay`, which bae-macos's hosted
// tests add their windows' display with too: apps/bae-ios/test.sh compiles this
// file with the harness's files that `builds shots harness mac` writes.

import AppKit

/// Adds the display once AppKit has started, and keeps it until the program
/// ends.
@MainActor
final class HostedTestsDisplay: NSObject, NSApplicationDelegate {
    /// The display's size, in points: room for the iPhone app's window and
    /// its title bar.
    private static let size = CGSize(width: 800, height: 1_000)

    private var display: ShotDisplay?

    func applicationDidFinishLaunching(_ notification: Notification) {
        Task {
            do {
                let display = try await ShotDisplay.add(size: Self.size)
                self.display = display
                print(display.id)
                fflush(stdout)
                // The display lasts until the run closes this program's input,
                // or ends.
                Thread.detachNewThread {
                    _ = FileHandle.standardInput.readDataToEndOfFile()
                    exit(0)
                }
            }
            catch {
                FileHandle.standardError.write(Data("\(error)\n".utf8))
                exit(1)
            }
        }
    }
}

@main
enum HostedTestsDisplayProgram {
    @MainActor
    static func main() {
        let application = NSApplication.shared
        let display = HostedTestsDisplay()
        application.delegate = display
        // No Dock icon, and never the front app.
        application.setActivationPolicy(.prohibited)
        withExtendedLifetime(display) { application.run() }
    }
}
