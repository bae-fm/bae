import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// The step that asks the person's name and creates a library.
extension WelcomeInteractionTests {
    @Test("Typing a name turns on Create")
    func typingANameTurnsOnCreate() async throws {
        try await WelcomeWindow.with { welcome in
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.withKeyFocus {
                try await welcome.count(.welcome(.typeCreatorName)) {
                    try welcome.type("N")
                }
            }
            #expect(try welcome.fieldValues().contains("N"))
            #expect(try welcome.control("Create")?.enabled == true)
        }
    }

    @Test("Cancel returns from the name step to the welcome")
    func cancelCreationReturnsToWelcome() async throws {
        try await WelcomeWindow.with { welcome in
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.countPress(
                .welcome(.cancelLibraryCreation),
                "Cancel"
            )
            #expect(try welcome.control("Create new library…") != nil)
            #expect(try !welcome.shows("Start a new library"))
            welcome.expectChooserReads()
        }
    }

    /// Core runs a creation to its end, so the step offers no way out while it
    /// runs.
    @Test("Cancel is off while the library is created")
    func cancelIsOffWhileTheLibraryIsCreated() async throws {
        try await WelcomeWindow.with { welcome in
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.withKeyFocus {
                try welcome.type("Nora")
                try await welcome.settle()
                welcome.host.line.hold(call: "createLibrary")
                try welcome.press("Create")
                try await welcome.held("createLibrary")
                try await welcome.settle()
                #expect(try welcome.control("Cancel")?.enabled == false)
                try await welcome.count(.welcome(.escapeLibraryCreation)) {
                    try HostedInput.dispatch(.escape, in: welcome.window)
                }
                #expect(try welcome.shows("Start a new library"))
                try #require(
                    welcome.host.line.handOnHeld(call: "createLibrary")
                )
                try await welcome.settle { welcome.app.libraryIsOpen }
            }
        }
    }

    @Test("Escape leaves the Add library sheet open during a creation")
    func escapeLeavesTheSheetOpenWhileTheLibraryIsCreated() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.library.title)
                try await welcome.settle { welcome.app.libraryIsOpen }
                try await welcome.app.chooseInFileMenu("New Library…")
                try await welcome.settle {
                    welcome.window.attachedSheet?.isKeyWindow == true
                }
                try welcome.press("Add library…", role: "AXPopUpButton")
                try await welcome.settle { !OpenMenu.titles().isEmpty }
                try OpenMenu.press("Create new library…")
                try await welcome.settle()
                try welcome.type("Nora")
                try await welcome.settle()
                welcome.host.line.hold(call: "createLibrary")
                try welcome.press("Create")
                try await welcome.held("createLibrary")
                try await welcome.settle()
                let sheet = try #require(welcome.window.attachedSheet)
                try await welcome.count(.welcome(.escapeNewLibrarySheet)) {
                    try HostedInput.dispatch(.escape, in: sheet)
                }
                #expect(welcome.window.attachedSheet === sheet)
                #expect(try welcome.shows("Start a new library"))
                try #require(
                    welcome.host.line.handOnHeld(call: "createLibrary")
                )
                try await welcome.settle {
                    welcome.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("Create sends the name to core and opens the new library")
    func createOpensTheNewLibrary() async throws {
        try await WelcomeWindow.with { welcome in
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.withKeyFocus {
                try welcome.type("Nora")
                try await welcome.settle()
            }
            try await welcome.countPress(
                .welcome(.createWelcomeLibrary),
                "Create"
            ) {
                welcome.app.libraryIsOpen
            }
            #expect(
                welcome.calls("createLibrary") == ["nil, Nora, Test Mac, setup"]
            )
            #expect(welcome.calls("openOpenedLibrary") == ["true"])
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test(
        "A library that core can't create shows why and turns Cancel on again"
    )
    func aFailedCreationTurnsCancelOn() async throws {
        try await WelcomeWindow.with { welcome in
            welcome.host.createError.change {
                $0 = .Diagnostic(
                    category: .internal,
                    detail: "The fixture cannot create it"
                )
            }
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.withKeyFocus {
                try welcome.type("Nora")
                try await welcome.settle()
            }
            try await welcome.countPress(
                .welcomeRecovery(.failCreation),
                "Create"
            ) {
                try welcome.shows("Something went wrong.")
            }
            #expect(try welcome.control("Cancel")?.enabled == true)
            #expect(!welcome.app.libraryIsOpen)
            try await welcome.countPress(
                .welcome(.cancelLibraryCreation),
                "Cancel"
            )
            #expect(try welcome.control("Create new library…") != nil)
        }
    }
}
