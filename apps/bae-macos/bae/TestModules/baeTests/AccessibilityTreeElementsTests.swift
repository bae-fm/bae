import Testing

@testable import ShotsHarness
@testable import baeTestSupport

@Suite("Accessibility tree elements")
struct AccessibilityTreeElementsTests {
    @Test
    func theNodesUnderOneNameTheirParentsAmongThemselves() {
        let tree = [
            Self.node("root", parent: nil),
            Self.node("sheet", parent: 0),
            Self.node("group", parent: 1),
            Self.node("text", parent: 2),
        ]

        let sheet = AccessibilityTree.nodes(under: 1, in: tree)

        #expect(sheet.map(\.title) == ["group", "text"])
        #expect(sheet.map(\.parent) == [nil, 0])
        let group = AccessibilityTree.nodes(under: 0, in: sheet)
        #expect(group.map(\.title) == ["text"])
    }

    /// A node with a title and a parent, and nothing else to tell it by.
    private static func node(
        _ title: String,
        parent: Int?
    ) -> AccessibilityTree.Node {
        AccessibilityTree.Node(
            role: "AXGroup",
            subrole: nil,
            title: title,
            description: nil,
            placeholder: nil,
            value: nil,
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            enabled: true,
            selected: nil,
            focused: nil,
            selection: nil,
            style: nil,
            parent: parent
        )
    }
}
