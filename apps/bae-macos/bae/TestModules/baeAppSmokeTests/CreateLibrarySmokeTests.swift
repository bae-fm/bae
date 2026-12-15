import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The welcome creates a library through the real host, and the app opens
/// it. The bundle's other tests share the app's one open library, so the
/// test opens that library again once it has seen the new one's screen.
///
/// Spec, §11.9: the Mac's four smoke tests run the real core.
@MainActor
@Suite("Creating a library on the real core")
struct CreateLibrarySmokeTests {
    @Test(
        "The welcome's Create new library makes a library and the app opens it"
    )
    func theWelcomeCreatesALibraryAndTheAppOpensIt() async throws {
        let delegate = AppHost.delegate
        let first = try await GridHost.core().libraryId
        try await GridWindow.open(.landscape) { run in
            try await run.focus()
            try run.choose("Close Library", in: "File")
            try await run.settled("the welcome to list the library", within: 15)
            {
                try run.lists("Your music, everywhere")
            }

            try await run.settled("the welcome to offer Add library…") {
                try run.element(named: "Add library…", as: .popUpButton) != nil
            }
            try run.press("Add library…", as: .popUpButton)
            try await run.chooseInMenu("Create new library…")
            try await run.settled("the name step to show") {
                try run.lists("Start a new library")
            }
            try await run.focus()
            try run.type("Smoke")
            try await run.settled("Create to be enabled by the name") {
                try run.enabledControl(
                    of: .button,
                    in: run.window,
                    subject: "the window",
                    named: { $0 == "Create" }
                ) != nil
            }
            try run.press("Create")

            try await run.settled(
                "the app to open the new library",
                within: 30
            ) {
                GridHost.libraryIsOpen
                    && delegate.appService?.libraryId != first
            }
            try await run.settled("the new library's grid to show") {
                try run.lists("No albums")
            }

            // Back to the library the other tests read; opening a library
            // closes the one it replaces.
            delegate.openLocalLibrary(id: first)
            try await run.settled("the first library to open again", within: 30)
            {
                GridHost.libraryIsOpen
                    && delegate.appService?.libraryId == first
            }
        }
    }
}
