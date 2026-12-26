import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The sheet's question about merging the artist with a composer: both people,
/// the page they become, and which of the two names it keeps.
///
/// Spec, §2.3, *Editing a person*: on a Mac, Windows and Linux, a screen reader
/// reads the two names as radio buttons and reads the chosen one as selected,
/// and the sheet closes when one of the two people leaves the library. A failed
/// read of what the merge gives shows why and keeps the field and its list,
/// whose **Merge…** reads again. A merge that fails keeps the sheet and the
/// chosen name and shows why.
extension PersonMergeInteractionTests {
    private static let artist = FakePeopleState.personId("Artist")
    private static let composer = FakePeopleState.personId("Composer 01")
    private static let question = "Merge Artist and Composer 01?"

    private static let refusal = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "locked"
    )

    @Test("A refused merge shows why and keeps the sheet and the picked name")
    func aFailedMergeKeepsTheSheetAndTheChoice() async throws {
        let line = try #require(DisplayError(Self.refusal)).line
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            run.handle.fakePeople.mergePeopleError.change {
                $0 = Self.refusal
            }
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeQuestion()
                try run.press(try run.nameChoice("Composer 01", in: sheet))
                try await run.settled("Composer 01 to be chosen") {
                    try run.chosenNames(in: sheet) == ["Composer 01"]
                }

                try run.press(try run.listedControl(named: "Merge", in: sheet))

                try await run.settled("the failed merge to show") {
                    sheet.attachedSheet != nil
                }
                let alert = try #require(sheet.attachedSheet)
                let words = try run.alertWords(in: alert)
                #expect(words.contains { $0.contains(line) }, "\(words)")
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    sheet.attachedSheet == nil
                }
                #expect(run.window.attachedSheet === sheet)
                #expect(try run.chosenNames(in: sheet) == ["Composer 01"])
                #expect(
                    try run.enabledLayerControl(named: "Merge", in: sheet)
                        != nil
                )
                #expect(
                    run.calls("mergePeople")
                        == ["\(Self.artist), \(Self.composer), other"]
                )
            }
        }
    }

    @Test("A failed read of the preview keeps the finder, and Merge… reads it")
    func aFailedPreviewKeepsTheFinderAndMergeReadsAgain() async throws {
        let line = try #require(DisplayError(Self.refusal)).line
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            run.handle.fakePeople.mergePreviewError.change {
                $0 = Self.refusal
            }
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.pickMergePerson()

                try run.press(try run.listedControl(named: "Merge…", in: sheet))

                try await run.settled("the failed read to show") {
                    sheet.attachedSheet != nil
                }
                let alert = try #require(sheet.attachedSheet)
                let words = try run.alertWords(in: alert)
                #expect(words.contains { $0.contains(line) }, "\(words)")
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    sheet.attachedSheet == nil
                }
                let kept = try run.layerWords(in: sheet)
                #expect(
                    kept.contains("Merge Artist with"),
                    "the sheet shows \(kept)"
                )

                run.handle.fakePeople.mergePreviewError.change { $0 = nil }
                try run.press(try run.listedControl(named: "Merge…", in: sheet))
                try await run.settled("the question to show") {
                    try run.layerWords(in: sheet).contains(Self.question)
                }
                #expect(run.calls("subscribeMergePreview").count == 2)
            }
        }
    }

    @Test("A second picked person's preview replaces the first pair's read")
    func replacingAMergePreviewUsesTheSelectedPair() async throws {
        let second = FakePeopleState.personId("Composer 02")
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            run.handle.fakePeople.publishMergePreview(
                Self.preview(with: "Composer 02"),
                firstId: Self.artist,
                secondId: second
            )
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.pickMergePerson()
                let read = "MergePreviewSubscription"
                run.app.line.hold(read: read)
                try run.press(try run.listedControl(named: "Merge…", in: sheet))
                try await run.settled("the first preview to be asked for") {
                    run.calls("subscribeMergePreview").count == 1
                }
                try run.press(
                    try await run.layerControl(
                        containing: "Composer 02",
                        "the found Composer 02"
                    )
                )
                try await run.settled("Composer 02 to be picked")
                #expect(try await run.foundSelected() == [false, true])
                try run.press(try run.listedControl(named: "Merge…", in: sheet))
                try await run.settled("the second preview to be asked for") {
                    run.calls("subscribeMergePreview").count == 2
                }

                run.app.line.release(call: read)

                try await run.settled("the second pair's question") {
                    try run.layerWords(in: sheet)
                        .contains("Merge Artist and Composer 02?")
                }
                #expect(try run.chosenNames(in: sheet) == ["Artist"])
                let words = try run.layerWords(in: sheet)
                #expect(
                    !words.contains { $0.contains("Composer 01") },
                    "the sheet shows \(words)"
                )
                let open = run.app.line.openReads.filter {
                    $0.subscription.name == read
                }
                #expect(open.count == 1, "\(open)")
            }
        }
    }

    @Test("The question closes once one of the two people is gone")
    func aPersonWhoLeavesClosesTheQuestion() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                _ = try await run.openMergeQuestion()

                run.handle.fakePeople.publishMergePreview(
                    nil,
                    firstId: Self.artist,
                    secondId: Self.composer
                )

                try await run.settled("the question to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("Cancel closes the question and merges nobody")
    func cancelClosesTheMergeQuestion() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeQuestion()
                let cancel = try run.listedControl(named: "Cancel", in: sheet)

                let over = try await run.overBudget(
                    .cancelMergeQuestion,
                    settling: "the question to close",
                    until: { run.window.attachedSheet == nil }
                ) {
                    try run.press(cancel)
                }

                #expect(run.calls("mergePeople").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "The other person's name shows on the merged page, and Merge sends it"
    )
    func choosingTheOtherNameRenamesTheMergedPage() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeQuestion()
                #expect(try run.mergedName(in: sheet) == "Artist")
                let choice = try run.nameChoice("Composer 01", in: sheet)

                let over = try await run.overBudget(
                    .pickKeptName,
                    settling: "the merged page to take the name",
                    until: { true }
                ) {
                    try run.press(choice)
                    try await run.settled("Composer 01 to be chosen") {
                        try run.chosenNames(in: sheet) == ["Composer 01"]
                    }
                }

                #expect(try run.mergedName(in: sheet) == "Composer 01")
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try run.press(try run.listedControl(named: "Merge", in: sheet))
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(
                    run.calls("mergePeople")
                        == ["\(Self.artist), \(Self.composer), other"]
                )
            }
        }
    }

    @Test("Return goes from the picked person to the question, then merges")
    func enterGoesOnAndMerges() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.pickMergePerson()

                let content = try #require(sheet.contentView)
                #expect(
                    try HostedInput.keyEquivalent(.return, in: content),
                    "no button of the finder takes Return"
                )
                try await run.settled("the question to show") {
                    try run.layerWords(in: sheet).contains(Self.question)
                }
                #expect(
                    try HostedInput.keyEquivalent(.return, in: content),
                    "no button of the question takes Return"
                )

                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(
                    run.calls("mergePeople")
                        == ["\(Self.artist), \(Self.composer), this"]
                )
            }
        }
    }

    @Test("VoiceOver reads the two people, then the two names")
    func theQuestionReadsBothPeopleThenTheNames() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeQuestion()

                let names = ["Artist", "Composer 01"]
                let read = try AccessibilityTree.layerNodes(in: sheet)
                    .compactMap { node -> String? in
                        if node.role
                            == NSAccessibility.Role.radioButton.rawValue
                        {
                            return node.names.first.map { "radio \($0)" }
                        }
                        return node.textWords.flatMap {
                            names.contains($0) ? $0 : nil
                        }
                    }

                // The two people's cards, the merged page's, then the choices.
                #expect(
                    read == [
                        "Artist", "Composer 01", "Artist",
                        "radio Artist", "radio Composer 01",
                    ]
                )
                #expect(try run.chosenNames(in: sheet) == ["Artist"])
            }
        }
    }

    @Test("Two presses on Merge make one call")
    func twoPressesOnMergeSendOneCall() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeQuestion()
                let merge = try run.listedControl(named: "Merge", in: sheet)
                run.app.line.hold(call: "mergePeople")

                try run.press(merge)
                try await run.settled("the merge to be asked for") {
                    !run.calls("mergePeople").isEmpty
                }
                try run.press(merge)
                try await run.settled("the second press to do its work")
                run.app.line.release(call: "mergePeople")

                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(run.calls("mergePeople").count == 1)
            }
        }
    }

    /// The preview of merging the artist with the person named `name`.
    private static func preview(with name: String) -> BridgeMergePreview {
        let person = { (name: String) in
            BridgeMergePerson(
                head: BridgePersonHead(
                    personId: FakePeopleState.personId(name),
                    name: name,
                    picture: nil,
                    alsoKnownAs: nil,
                    linked: [],
                    unlinked: []
                ),
                sections: []
            )
        }
        return BridgeMergePreview(
            first: person("Artist"),
            second: person(name),
            merged: BridgeMergedPage(picture: nil, sections: [])
        )
    }
}

extension HarnessWindow {
    /// Opens the merge sheet and picks Composer 01 from everyone it lists as
    /// it opens, as setup.
    fileprivate func pickMergePerson() async throws -> NSWindow {
        let sheet = try await openMergeSheet()
        try press(
            try await layerControl(
                containing: "Composer 01",
                "the found Composer 01"
            )
        )
        try await settled("Merge… to be enabled") {
            try enabledLayerControl(named: "Merge…", in: sheet) != nil
        }
        return sheet
    }

    /// The sheet's question about merging the artist with Composer 01, as
    /// setup.
    fileprivate func openMergeQuestion() async throws -> NSWindow {
        let sheet = try await pickMergePerson()
        try press(try listedControl(named: "Merge…", in: sheet))
        try await settled("the question to show") {
            try layerWords(in: sheet)
                .contains("Merge Artist and Composer 01?")
        }
        return sheet
    }

    /// The radio row of `sheet` that chooses the name `name`.
    fileprivate func nameChoice(_ name: String, in sheet: NSWindow) throws
        -> LayerControl
    {
        let node = try #require(
            try AccessibilityTree.layerNodes(in: sheet)
                .first {
                    $0.role == NSAccessibility.Role.radioButton.rawValue
                        && $0.names.contains(name)
                },
            "the sheet lists no choice \(name)"
        )
        return LayerControl(window: sheet, node: node)
    }

    /// The names the question's radio buttons read as selected.
    fileprivate func chosenNames(in sheet: NSWindow) throws -> [String] {
        AccessibilityTree.selectedRadioNames(
            in: try AccessibilityTree.layerNodes(in: sheet)
        )
    }

    /// The name on the merged page's card, which is the last card before the
    /// choices, ahead of its sections.
    fileprivate func mergedName(in sheet: NSWindow) throws -> String {
        let texts = try AccessibilityTree.layerNodes(in: sheet)
            .compactMap(\.textWords)
        let albums = try #require(
            texts.lastIndex(of: "Albums"),
            "the preview lists no albums: \(texts)"
        )
        return texts[albums - 1]
    }
}
