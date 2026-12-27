import AppKit
import BaeKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The names an album page and its Details sheet link, over a fake core: a
/// name that takes two lines, and a line of artists that the header cuts. Each
/// interaction checks each view's work against its budget.
///
/// Spec, §2.4: a link underlines under the pointer, and a screen reader reads
/// the words between linked names.
@MainActor
@Suite("Linked names on an album's page", .serialized)
struct LinkedNamesTests {
    /// Producers whose sentence wraps between the words of a name in the
    /// Details sheet's names column.
    private nonisolated static let producers = [
        "Alder Finchley", "Bram Ostrowski", "Cleo Vantablack",
        "Dorian Meadowcroft", "Edith Harrowgate", "Fenwick Albemarle",
        "Greta Winterbourne", "Hollis Quarrington",
    ]

    @Test(
        "A credit's name on two lines opens its person from each",
        arguments: 0..<2
    )
    func aCreditNameThatWrapsOpensFromEachLine(line: Int) async throws {
        let pages = PageAlbum.releases {
            $0.details.creditSections = [
                .production(
                    credits: [
                        .init(
                            role: .word("Producer"),
                            people: Self.people,
                            picture: nil,
                            tracks: nil
                        )
                    ]
                )
            ]
        }
        try await PageAlbum.open(pages: pages) { run in
            try await run.withKeyFocus {
                try await run.openDetails(
                    from: run.enabledElement(named: "Details"),
                    showing: Self.producers[0]
                )
                let sheet = try #require(run.window.attachedSheet)
                let text = try Self.sentence(
                    saying: Self.producers[0],
                    in: sheet
                )
                let wrapped = try Self.wrappedName(in: text)
                let point = wrapped.lines[line].center
                let over = try await run.overBudget(.details(.openArtist)) {
                    try HostedInput.click(at: point, in: sheet)
                }
                #expect(run.window.attachedSheet == nil)
                #expect(
                    run.target.uiStore.libraryPages
                        == [.person("person-\(wrapped.index)")]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("VoiceOver reads the whole line of artists that the header cuts")
    func aScreenReaderReadsTheArtistsPastTheCut() async throws {
        let names = ["o", "n", "u"].map { String(repeating: $0, count: 60) }
        try await PageAlbum.open(pages: Self.pages(artists: names)) { run in
            let sentence = NameSentence(line: Self.line(names))
                .runs.map(\.text).joined()
            let text = try Self.sentence(saying: names[0], in: run.window)
            #expect(Self.isCut(text))
            #expect(try run.windowWords().contains(sentence))
            #expect(try run.element(named: names[0], as: .link) != nil)
        }
    }

    @Test("A name on two lines stays underlined under the pointer")
    func aWrappedNameStaysUnderlinedUnderThePointer() async throws {
        try await HostedComponent.hosting(
            LinkedNamesText(
                people: Self.people,
                text: .body,
                linkColor: Theme.accent,
                wordColor: Theme.textPrimary,
                onOpen: { _ in }
            )
            .frame(width: 200),
            size: NSSize(width: 240, height: 240)
        ) { component in
            let text = try Self.sentence(
                saying: Self.producers[0],
                in: component.window
            )
            let wrapped = try Self.wrappedName(in: text)
            let first = wrapped.lines[0].center
            try await component.interact(.albumDetail(.hoverLinkedName)) {
                try HostedInput.hover(
                    at: first,
                    in: text,
                    of: component.window
                )
                try HostedInput.move(
                    to: first,
                    in: text,
                    of: component.window
                )
            }
            #expect(Self.isUnderlined(wrapped.range, in: text))
            try await component.interact(.albumDetail(.hoverLinkedName)) {
                try HostedInput.move(
                    to: wrapped.lines[1].center,
                    in: text,
                    of: component.window
                )
            }
            #expect(Self.isUnderlined(wrapped.range, in: text))
        }
    }

    @Test("A click on an artist whose name the header cuts opens their page")
    func anArtistCutInItsMiddleOpensItsPage() async throws {
        // Wider than the window.
        let names = ["Artist", String(repeating: "o", count: 300)]
        try await PageAlbum.open(pages: Self.pages(artists: names)) { run in
            let text = try Self.sentence(saying: names[0], in: run.window)
            #expect(Self.isCut(text))
            let name = (text.string as NSString).range(of: names[1])
            let box = try #require(try Self.boxes(of: name, in: text).first)
            let shown = box.intersection(text.convert(text.bounds, to: nil))
            try #require(!shown.isEmpty, "the window shows none of the name")
            let point = shown.center
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .personAndWorkPages(.openArtistFromAlbum)
                ) {
                    try HostedInput.click(at: point, in: run.window)
                }
                #expect(
                    run.target.uiStore.libraryPages == [.person("person-1")]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// SwiftUI can measure a sentence of names again after its view is placed.
    @Test(
        "A sentence of names measures the same after it is placed",
        arguments: [
            (words: producers[0..<2].joined(separator: ", "), oneLine: true),
            (words: producers[0], oneLine: false),
            (words: producers.joined(separator: ", "), oneLine: false),
        ],
        [240, nil] as [CGFloat?]
    )
    func aPlacedSentenceMeasuresTheSame(
        sentence: (words: String, oneLine: Bool),
        offer: CGFloat?
    ) {
        let view = LinkSentenceTextView()
        view.oneLine = sentence.oneLine
        view.show(
            [LinkSentenceTextView.Run(text: sentence.words, isLink: true)],
            text: .body,
            linkColor: .linkColor,
            wordColor: .labelColor,
            pointerOver: nil
        )
        let measured = view.size(fitting: offer)
        view.frame = NSRect(origin: .zero, size: measured)
        view.layout()
        #expect(view.size(fitting: offer) == measured)
    }

    /// The producers, each with a page of its own.
    private static var people: [BridgeNameLink] {
        producers.enumerated()
            .map { index, name in
                .init(
                    name: name,
                    link: .artist(id: "person-\(index)"),
                    picture: nil
                )
            }
    }

    private static func line(_ names: [String]) -> BridgeCreditLine {
        BridgeCreditLine(
            names: names.enumerated()
                .map { index, name in
                    .init(
                        name: name,
                        join: nil,
                        link: .artist(id: "person-\(index)")
                    )
                }
        )
    }

    /// The album's page with `artists` on the album's line.
    private static func pages(artists: [String]) -> [FakeAlbumPage] {
        PageAlbum.releases { $0.album.artistLine = line(artists) }
    }

    /// The text view in `window` that draws the sentence with `name` in it.
    private static func sentence(saying name: String, in window: NSWindow)
        throws -> NSTextView
    {
        let content = try #require(window.contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSTextView }
                .first { $0.string.contains(name) },
            "the window draws no sentence with \(name)"
        )
    }

    /// The boxes of `range`'s characters on each line of `text` they are on,
    /// in the window's coordinates.
    private static func boxes(of range: NSRange, in text: NSTextView) throws
        -> [CGRect]
    {
        let layout = try #require(text.layoutManager)
        let container = try #require(text.textContainer)
        var boxes: [CGRect] = []
        let glyphs = layout.glyphRange(
            forCharacterRange: range,
            actualCharacterRange: nil
        )
        layout.enumerateLineFragments(forGlyphRange: glyphs) {
            _,
            _,
            _,
            line,
            _ in
            let box = layout.boundingRect(
                forGlyphRange: NSIntersectionRange(line, glyphs),
                in: container
            )
            boxes.append(text.convert(box, to: nil))
        }
        return boxes
    }

    /// A producer's name that takes two lines of a sentence: its place among
    /// the producers, its characters and its box on each line.
    private struct WrappedName {
        let index: Int
        let range: NSRange
        let lines: [CGRect]
    }

    /// The first of the producers' names that takes two lines of `text`.
    private static func wrappedName(in text: NSTextView) throws -> WrappedName {
        for (index, name) in producers.enumerated() {
            let range = (text.string as NSString).range(of: name)
            let lines = try boxes(of: range, in: text)
            if lines.count == 2 {
                return WrappedName(index: index, range: range, lines: lines)
            }
        }
        return try #require(nil, "no name takes two lines: \(text.string)")
    }

    private static func isCut(_ text: NSTextView) -> Bool {
        guard let layout = text.layoutManager else { return false }
        return layout.truncatedGlyphRange(inLineFragmentForGlyphAt: 0).location
            != NSNotFound
    }

    private static func isUnderlined(_ range: NSRange, in text: NSTextView)
        -> Bool
    {
        guard let storage = text.textStorage else { return false }
        return (range.location..<range.upperBound)
            .allSatisfy {
                storage.attribute(
                    .underlineStyle,
                    at: $0,
                    effectiveRange: nil
                ) != nil
            }
    }
}
