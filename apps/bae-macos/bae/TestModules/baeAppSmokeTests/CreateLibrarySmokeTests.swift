import BaeKitServices
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The welcome creates a library through the real host, and the app opens
/// it. The bundle's other tests share the app's one open library, so the
/// test opens that library again once it has seen the new one's screen, or
/// has failed, and then removes the library it created, so that its next run
/// finds the welcome as this one did.
///
/// Spec, §11.9: the Mac's four smoke tests run the real core.
@MainActor
@Suite("Creating a library on the real core")
struct CreateLibrarySmokeTests {
    @Test(
        "The welcome's Create new library makes a library and the app opens it"
    )
    func theWelcomeCreatesALibraryAndTheAppOpensIt() async throws {
        let first = try await GridHost.core().libraryId
        try await GridWindow.openSmoke { run in
            do {
                try await createAndOpen(in: run, first: first)
            }
            catch {
                do { try await Self.removeLibraries(but: first) }
                catch let removing { Issue.record(removing) }
                throw error
            }
            try await Self.removeLibraries(but: first)
        }
    }

    private func createAndOpen(in run: GridWindow, first: String) async throws {
        let delegate = AppHost.delegate
        try await run.reopeningTheLibrary {
            try await run.withKeyFocus {
                try run.choose("Close Library", in: "File")
                try await run.settled(
                    "the welcome to list the library",
                    within: 15
                ) {
                    try run.lists("Your music, everywhere")
                }

                try await run.settled("the welcome to offer Add library…") {
                    try run.element(named: "Add library…", as: .popUpButton)
                        != nil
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
            }
        }
    }

    /// Removes each closed library of this Mac but `kept`, as the welcome's
    /// Delete does once the person confirms what it loses. A failed test may
    /// leave the app with the created library open, since opening `kept`
    /// again can fail too, and a removal takes only a closed library.
    private static func removeLibraries(but kept: String) async throws {
        let services = AppHost.delegate.requiredApplicationServices
        let removals = services.libraryRemovals
        let open = AppHost.delegate.appService?.libraryId
        for library in try await services.host.listLibraries().libraries
        where library.id != kept && library.id != open {
            var counted: RemovalLoss?
            await removals.count(closedLibrary: library) { counted = $0 }.value
            let loss = try #require(
                counted,
                "what removing \(library.id) loses: \(String(describing: removals.failed))"
            )
            await removals.remove(closedLibrary: library, losing: loss).value
            #expect(removals.failed == nil, "removing \(library.id)")
        }
    }
}
