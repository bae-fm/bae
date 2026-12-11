import Testing

@testable import LibraryKit

struct MacLibraryRowRemovalTests {
    @Test("a row's remove button is labelled with the name it removes")
    func labelNamesTheRemovedRow() {
        let removal = MacLibraryRow.Removal(name: "Person Name") {}
        #expect(removal.label == "Remove Person Name")
    }
}
