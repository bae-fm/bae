import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import FormFields
@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Where a field shows its text and its hint in each layout direction. The
/// Arabic and Hebrew translations are laid out from the right.
@MainActor
struct FieldDirectionTests {
    private static let width: CGFloat = 400
    private static let height: CGFloat = 32
    /// How far AppKit's view of a field reaches past the field's frame on each
    /// side, so in the view's coordinates the frame runs from `left` to
    /// `right`.
    private static let reach: CGFloat = 2
    private static var left: CGFloat { reach }
    private static var right: CGFloat { width + reach }

    @Test
    func aHebrewValueStartsAtTheRight() async throws {
        let first = try await boxes(at: [0], of: "אבגד", in: .rightToLeft)
        #expect(abs(first[0].maxX - Self.right) < 1, "\(first)")
    }

    @Test
    func anArabicValueStartsAtTheRight() async throws {
        let first = try await boxes(at: [0], of: "ابجد", in: .rightToLeft)
        #expect(abs(first[0].maxX - Self.right) < 1, "\(first)")
    }

    @Test
    func aHebrewValueStaysAtTheLeftInEnglish() async throws {
        // The last letter of a Hebrew value is its leftmost.
        let last = try await boxes(at: [3], of: "אבגד", in: .leftToRight)
        #expect(abs(last[0].minX - Self.left) < 1, "\(last)")
    }

    @Test
    func aLatinValueEndsAtTheRightAndReadsFromTheLeft() async throws {
        let letters = try await boxes(
            at: Array(0..<6),
            of: "/ab/cd",
            in: .rightToLeft
        )
        let starts = letters.map(\.minX)
        #expect(starts == starts.sorted(), "\(starts)")
        #expect(abs(letters[5].maxX - Self.right) < 1, "\(letters)")
    }

    @Test
    func theDotsOfAPasswordStartAtTheRight() async throws {
        let ends = try await boxes(
            at: [0, 2],
            of: "abc",
            in: .rightToLeft,
            kind: .secret
        )
        #expect(
            ends.contains { abs($0.maxX - Self.right) < 1 },
            "\(ends)"
        )
        #expect(ends.allSatisfy { $0.minX > Self.width / 2 }, "\(ends)")
    }

    /// The hint is in Latin letters, so that the layout's direction alone puts
    /// it at the right.
    @Test
    func anEmptyFieldStartsAtTheRight() async throws {
        let caret = try await boxes(
            at: [0],
            of: "",
            in: .rightToLeft,
            placeholder: "Filter"
        )
        #expect(abs(caret[0].midX - Self.right) <= 2, "\(caret)")

        let field = BoxedTextEditor(text: .constant(""), placeholder: "Filter")
        try await withField(field, in: .rightToLeft) { _, field in
            let ink = try inkColumns(of: field)
            #expect(abs(ink.upperBound - Self.right) < 2, "\(ink)")
            #expect(ink.lowerBound > Self.width / 2, "\(ink)")
        }
    }

    /// Each long value's first letter is taller than each of its others.
    private static let longLatinValue =
        "l"
        + Array(repeating: "anemone sorrow", count: 8).joined(separator: " ")
    private static let longHebrewValue =
        "ל" + Array(repeating: "אבגד הוזח", count: 8).joined(separator: " ")
    private static let narrowWidth: CGFloat = 100

    @Test
    func aLatinValueTooLongForItsFieldShowsItsStart() async throws {
        let field = BoxedTextEditor(text: .constant(Self.longLatinValue))
        try await withField(field, in: .rightToLeft) { window, field in
            try expectFirstLetterShows(in: field, at: .leading)
            try await expectCaretShowsAtTheEnd(of: field, in: window)
        }
    }

    @Test
    func aHebrewValueTooLongForItsFieldShowsItsStart() async throws {
        let field = BoxedTextEditor(text: .constant(Self.longHebrewValue))
        try await withField(field, in: .rightToLeft) { window, field in
            try expectFirstLetterShows(in: field, at: .trailing)
            try await expectCaretShowsAtTheEnd(of: field, in: window)
        }
    }

    @Test
    func aLongHebrewValueShowsItsStartWithoutTheFocus() async throws {
        let field = BoxedTextEditor(text: .constant(Self.longHebrewValue))
        try await withField(
            field,
            in: .leftToRight,
            width: Self.narrowWidth
        ) { _, field in
            try expectFirstLetterShows(in: field, at: .trailing)
        }
    }

    @Test
    func aCutHebrewValueShowsItsStartAndAnEllipsisWithoutTheFocus()
        async throws
    {
        let field = CommittedTextField(
            placeholder: "Name",
            value: Self.longHebrewValue,
            chrome: .inline,
            fillsWidth: true,
            onCommit: { _ in .stored }
        )
        try await withField(
            field,
            in: .leftToRight,
            width: Self.narrowWidth
        ) { _, field in
            try expectFirstLetterShows(in: field, at: .trailing)
            // An ellipsis's dots are lower than each letter is tall.
            let ink = try inkColumns(of: field)
            let leftmost = try inkRows(
                of: field,
                across: ink.lowerBound..<(ink.lowerBound + 1)
            )
            #expect(
                leftmost.upperBound - leftmost.lowerBound < 3,
                "the leftmost ink is in rows \(leftmost)"
            )
        }
    }

    /// The boxes of the characters at `offsets` of `value` in a focused field,
    /// in the field's coordinates.
    private func boxes(
        at offsets: [Int],
        of value: String,
        in direction: LayoutDirection,
        kind: BoxedTextEditor.Kind = .plain(),
        placeholder: String? = nil
    ) async throws -> [NSRect] {
        let field = BoxedTextEditor(
            text: .constant(value),
            kind: kind,
            placeholder: placeholder
        )
        return try await withField(field, in: direction) { window, field in
            HostedInput.focus(field, in: window)
            try await SnapshotTestSupport.settle(field)
            let editor = try #require(field.currentEditor() as? NSTextView)
            return try offsets.map { offset in
                editor.convert(try editor.characterBox(at: offset), to: field)
            }
        }
    }

    /// Hosts `field` in `direction`'s layout for the length of `body`.
    private func withField<Value>(
        _ field: some View,
        in direction: LayoutDirection,
        width: CGFloat = width,
        _ body: (NSWindow, NSTextField) async throws -> Value
    ) async throws -> Value {
        try await SnapshotTestSupport.withHostedWindow(
            AnyView(
                field
                    .frame(width: width, height: Self.height)
                    .environment(\.layoutDirection, direction)
            ),
            size: NSSize(width: width, height: Self.height)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            return try await body(window, field)
        }
    }

    /// Focuses `field`, moves the caret to the end of its value and checks that
    /// the value's end shows inside the field.
    private func expectCaretShowsAtTheEnd(
        of field: NSTextField,
        in window: NSWindow
    ) async throws {
        HostedInput.focus(field, in: window)
        try await SnapshotTestSupport.settle(field)
        let editor = try #require(field.currentEditor() as? NSTextView)
        try HostedInput.keyDown(.downArrow, in: window)
        try await SnapshotTestSupport.settle(field)
        let length = (editor.string as NSString).length
        #expect(editor.selectedRange() == NSRange(location: length, length: 0))
        let last = editor.convert(
            try editor.characterBox(at: length - 1),
            to: field
        )
        #expect(field.bounds.contains(NSPoint(x: last.midX, y: last.midY)))
    }

    /// Checks that the first letter of the value `field` shows, which is taller
    /// than each of its others, is the ink nearest `edge`, and near the field's
    /// own edge there.
    private func expectFirstLetterShows(
        in field: NSTextField,
        at edge: HorizontalEdge
    ) throws {
        let ink = try inkColumns(of: field)
        let letter: CGFloat = 4
        let end: Range<CGFloat>
        switch edge {
        case .leading:
            #expect(ink.lowerBound < Self.left + 10, "\(ink)")
            end = ink.lowerBound..<(ink.lowerBound + letter)
        case .trailing:
            #expect(ink.upperBound > field.bounds.width - 12, "\(ink)")
            end = (ink.upperBound - letter * 2)..<ink.upperBound
        }
        let first = try inkRows(of: field, across: end)
        // The letters in the middle of the field are no taller than an x.
        let middle = try inkRows(
            of: field,
            across: (ink.lowerBound + 20)..<(ink.upperBound - 20)
        )
        #expect(
            first.lowerBound < middle.lowerBound - 1,
            "the ink at the edge is in rows \(first), the rest in \(middle)"
        )
    }

    /// From the left edge of the leftmost ink `field` draws to the right edge
    /// of its rightmost, in points.
    private func inkColumns(of field: NSTextField) throws -> Range<CGFloat> {
        let bitmap = try SnapshotTestSupport.bitmap(of: field)
        let scale = CGFloat(bitmap.pixelsWide) / field.bounds.width
        let inked = try (0..<bitmap.pixelsWide)
            .filter { x in
                try (0..<bitmap.pixelsHigh)
                    .contains { y in try isInk(bitmap, x, y) }
            }
        let first = try #require(inked.first, "the field draws nothing")
        let last = try #require(inked.last)
        return CGFloat(first) / scale..<CGFloat(last + 1) / scale
    }

    /// The rows of the ink that `field` draws across `columns`, from the
    /// field's top, in points.
    private func inkRows(
        of field: NSTextField,
        across columns: Range<CGFloat>
    ) throws -> Range<CGFloat> {
        let bitmap = try SnapshotTestSupport.bitmap(of: field)
        let scale = CGFloat(bitmap.pixelsWide) / field.bounds.width
        let pixels =
            Int(columns.lowerBound * scale)..<Int(columns.upperBound * scale)
        let inked = try (0..<bitmap.pixelsHigh)
            .filter { y in
                try pixels.contains { x in try isInk(bitmap, x, y) }
            }
        let first = try #require(inked.first)
        let last = try #require(inked.last)
        return CGFloat(first) / scale..<CGFloat(last + 1) / scale
    }

    /// A field draws no background, so each pixel that isn't clear is ink.
    private func isInk(
        _ bitmap: NSBitmapImageRep,
        _ x: Int,
        _ y: Int
    ) throws -> Bool {
        try #require(bitmap.colorAt(x: x, y: y)).alphaComponent > 0.1
    }
}
