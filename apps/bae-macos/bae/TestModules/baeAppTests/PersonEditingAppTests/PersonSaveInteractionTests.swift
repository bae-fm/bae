import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person saves a person's editor and merges two people, in a window of the
/// test's own over a fake core (`FakePeopleState.runLibrary`), and check the
/// call the screen makes.
///
/// Spec, §2.3, *Editing a person*: Save writes what the person changed in one
/// write and closes the editor; *Merge…*: the sheet merges the page's person
/// with the one picked, keeping the page's own name first.
@MainActor
@Suite("Saving and merging people", .serialized)
struct PersonSaveInteractionTests {
    @Test("Save writes the added other name and closes the editor")
    func saveWritesTheAddedName() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let editor = try await run.openPersonEditor()
                try await run.type(
                    "Edited Alias",
                    intoFieldOf: editor,
                    named: "Another name"
                )
                try run.press(
                    try await run.layerControl(
                        named: "+ Add",
                        "the editor's + Add"
                    )
                )
                try await run.settled("the name to join the other names")
                let save = try await run.layerControl(
                    named: "Save",
                    "the editor's Save"
                )

                let over = try await run.overBudget(
                    .personSheet(.savePerson),
                    settling: "the editor to close on the saved name",
                    until: { run.window.attachedSheet == nil }
                ) {
                    try run.press(save)
                }

                let saved = run.app.line.calls.all.filter {
                    $0.name == "editPerson"
                }
                #expect(
                    saved.count == 1,
                    "the calls: \(run.app.line.calls.all)"
                )
                #expect(saved.first?.arguments.contains("Edited Alias") == true)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Spec, §9, *Across the apps*: closing a sheet does not stop a write the
    /// person started there, and a failure that arrives afterwards shows in
    /// an alert.
    @Test("A save goes on after the editor closes, and its failure shows")
    func savingGoesOnAfterClose() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            run.app.handle.fakePeople.editPersonError.change { $0 = refusal }
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let editor = try await run.openPersonEditor()
                try await run.saveAnAliasHeld(in: editor)
                let cancel = try await run.layerControl(
                    named: "Cancel",
                    "the editor's Cancel"
                )
                try run.press(cancel)
                try await run.settled("the editor to close") {
                    run.window.attachedSheet == nil
                }
                let over = try await run.overBudget(
                    .leaving(.failAPersonSaveAfterClosingTheEditor),
                    settling: "the failed save to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: "editPerson"))
                }
                let alert = try #require(run.window.attachedSheet)
                let line = try #require(DisplayError(refusal)).line
                #expect(
                    try run.alertWords(in: alert)
                        .contains { $0.contains(line) }
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A save that fails after its library closed still shows why")
    func savingFailsAfterTheLibraryCloses() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        let handle = PeopleWindow.handle()
        handle.fakePeople.editPersonError.change { $0 = refusal }
        try await FakeApp.with(handle: handle) { app in
            let delegate = app.appDelegate()
            delegate.uiStore.setLibraryBrowserMode(.artists)
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                try await run.settled("the artists list to show") {
                    try run.element(named: "Artist", as: .button) != nil
                }
                try await run.pickPerson("Artist", showing: "Albums")
                try await run.withKeyFocus {
                    let editor = try await run.openPersonEditor()
                    try await run.saveAnAliasHeld(in: editor)
                    delegate.closeLibrary()
                    try await run.settled("the library to close") {
                        delegate.appService == nil
                            && run.window.attachedSheet == nil
                    }
                    let over = try await run.overBudget(
                        .leaving(.failAPersonSaveAfterClosingTheEditor),
                        settling: "the failed save to show",
                        until: { run.window.attachedSheet != nil }
                    ) {
                        #expect(run.app.line.handOnHeld(call: "editPerson"))
                    }
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                    try await run.closeAlert(
                        saying: try #require(DisplayError(refusal)).line
                    )
                }
            }
        }
    }

    @Test("Save with no change closes the editor and calls nothing")
    func aDraftWithNoChangeSendsNoCall() async throws {
        try await PersonEditorFixture.open { run, _ in
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save"
            )

            let over = try await run.overBudget(
                .personSheet(.savePerson),
                settling: "the editor to close",
                until: { run.window.attachedSheet == nil }
            ) {
                try run.press(save)
            }

            #expect(run.calls("editPerson").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A refused save keeps the draft, and the next Save sends it")
    func aSaveThatFailsKeepsTheDraftAndWorksAgain() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        try await PersonEditorFixture.open { run, editor in
            run.app.handle.fakePeople.editPersonError.change { $0 = refusal }
            try await run.type(
                "Edited Alias",
                intoFieldOf: editor,
                named: "Another name"
            )
            try run.press(
                try await run.layerControl(named: "+ Add", "the editor's + Add")
            )
            try await run.settled("the name to join the other names")
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save"
            )

            let over = try await run.overBudget(
                .personEditor(.refusePersonSave),
                settling: "the refusal to show",
                until: { editor.attachedSheet != nil }
            ) {
                try run.press(save)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            try await run.closeAlert(
                saying: try #require(DisplayError(refusal)).line
            )

            #expect(run.window.attachedSheet === editor)
            _ = try run.textField(showing: "Edited Alias", in: editor)

            run.app.handle.fakePeople.editPersonError.change { $0 = nil }
            try run.press(
                try await run.layerControl(named: "Save", "the editor's Save")
            )
            try await run.settled("the editor to close") {
                run.window.attachedSheet == nil
            }
            let edit = BridgePersonEdit(
                name: nil,
                nameChanges: [:],
                addedNames: ["Edited Alias"],
                texts: []
            )
            let saved = "\(FakePeopleState.personId("Artist")), \(edit)"
            #expect(run.calls("editPerson") == [saved, saved])
        }
    }

    @Test("Merge asks core to merge the two people and closes the sheet")
    func mergeAsksCoreToMerge() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                try await run.chooseFromPageMenu("Merge…")
                let sheet = try await run.openSheet()
                try run.press(
                    try await run.layerControl(
                        containing: "Composer 01",
                        "the found Composer 01"
                    )
                )
                try run.press(
                    try await run.layerControl(
                        named: "Merge…",
                        "the sheet's Merge…"
                    )
                )
                let merge = try await run.layerControl(
                    named: "Merge",
                    "the sheet's Merge"
                )

                let over = try await run.overBudget(
                    .personSheet(.mergePerson),
                    settling: "the sheet to close on the merged person",
                    until: { run.window.attachedSheet == nil }
                ) {
                    try run.press(merge)
                }

                let merged = run.app.line.calls.all.filter {
                    $0.name == "mergePeople"
                }
                #expect(
                    merged.count == 1,
                    "the calls: \(run.app.line.calls.all)"
                )
                #expect(
                    merged.first?.arguments
                        == "person-artist, person-composer-01, this"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension HarnessWindow {
    /// Adds an other name in the person's `editor`, presses **Save**, and
    /// returns once core holds the save.
    fileprivate func saveAnAliasHeld(in editor: NSWindow) async throws {
        try await type(
            "Edited Alias",
            intoFieldOf: editor,
            named: "Another name"
        )
        try press(
            try await layerControl(named: "+ Add", "the editor's + Add")
        )
        try await settled("the name to join the other names")
        let save = try await layerControl(named: "Save", "the editor's Save")
        app.line.hold(call: "editPerson")
        try press(save)
        try await settled("the save to be asked for") {
            !calls("editPerson").isEmpty
        }
    }
}
