import BaeKit
import Testing

@testable import bae

@Suite("A person editor's draft")
struct PersonEditDraftTests {
    @Test("an untouched draft writes nothing")
    func untouchedWritesNothing() {
        #expect(PersonEditDraft().edit == nil)
    }

    @Test("a rename goes by its key, as typed")
    func renameGoesByKey() throws {
        var draft = PersonEditDraft()
        draft.renamed["key-1"] = "M. Quill"
        let edit = try #require(draft.edit)
        #expect(edit.name == nil)
        #expect(edit.texts.isEmpty)
        guard case .rename(let name) = edit.nameChanges["key-1"] else {
            Issue.record("expected a rename")
            return
        }
        #expect(name == "M. Quill")
    }

    @Test("a removed name is removed even when it was renamed first")
    func removeWinsOverRename() throws {
        var draft = PersonEditDraft()
        draft.renamed["key-1"] = "M. Quill"
        draft.removed.insert("key-1")
        let edit = try #require(draft.edit)
        guard case .remove = edit.nameChanges["key-1"] else {
            Issue.record("expected a removal")
            return
        }
    }

    @Test("an added name goes in the same write")
    func addedNameGoesAlong() throws {
        var draft = PersonEditDraft()
        draft.added = [AddedName(text: "Mara Q.")]
        let edit = try #require(draft.edit)
        #expect(edit.addedNames == ["Mara Q."])
        #expect(edit.nameChanges.isEmpty)
    }

    @Test("a picked bio goes with its language and the source it came from")
    func pickedBioGoesWithSource() throws {
        var draft = PersonEditDraft()
        draft.bios["sv"] = BridgeBioEdit(
            text: "En sångerska.",
            picked: .wikipedia
        )
        let edit = try #require(draft.edit)
        let text = try #require(edit.texts.first)
        #expect(text.language == "sv")
        #expect(text.bio?.text == "En sångerska.")
        #expect(text.bio?.picked == .wikipedia)
        #expect(text.links == nil)
    }

    @Test("a picked name and picked links go in the same write")
    func pickedNameAndLinks() throws {
        var draft = PersonEditDraft()
        draft.name = BridgeNameEdit(name: "Mara Quill", source: .discogs)
        draft.links["en"] = BridgeLinksEdit(
            urls: ["https://example.com/a"],
            source: .musicBrainz
        )
        let edit = try #require(draft.edit)
        #expect(edit.name?.name == "Mara Quill")
        #expect(edit.name?.source == .discogs)
        #expect(edit.texts.first?.links?.urls == ["https://example.com/a"])
        #expect(edit.texts.first?.links?.source == .musicBrainz)
        #expect(edit.texts.first?.bio == nil)
    }
}
