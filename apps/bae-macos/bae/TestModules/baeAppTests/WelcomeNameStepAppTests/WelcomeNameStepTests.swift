import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// The welcome's name step, counted in a launch of its own. AppKit lays the
/// step's window out once more as its name field takes focus for each
/// earlier case of the launch that gave a text field focus in its own window,
/// and nothing that a case can close or reset ends that: not the windows and
/// their sheets, AutoFill's windows or the first responders. The step counts
/// 215 layout questions in a launch where no field took focus, 260 after the
/// welcome's invite case and 305 after the cases of the welcome's module, so
/// this module holds no other case.
@MainActor
@Suite("The welcome's name step")
struct WelcomeNameStepTests {
    @Test("Create new library asks for the creator's name")
    func createNewLibraryAsksForAName() async throws {
        try await WelcomeWindow.with { welcome in
            try await welcome.count(.startNewLibrary) {
                try HostedInput.keyDown(.return, in: welcome.window)
            }
            #expect(try welcome.shows("Start a new library"))
            #expect(try welcome.shows("Your name"))
            #expect(try welcome.control("Create")?.enabled == false)
        }
    }
}
