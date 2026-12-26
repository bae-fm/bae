import AppKit
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// A drag of strings over a point of a window, which a view's drop methods
/// read as a drag session.
final class FakeDrag: NSObject, NSDraggingInfo, @unchecked Sendable {
    let pasteboard = NSPasteboard(
        name: NSPasteboard.Name(UUID().uuidString)
    )
    let location: NSPoint
    let operations: NSDragOperation
    /// What the view under the drag answered it would do with it.
    @MainActor
    private var held: NSDragOperation = []

    /// A drag of `payload` as `type`, whose source allows `operations`, at
    /// `location` in the window.
    @MainActor
    convenience init(
        payload: String,
        type: NSPasteboard.PasteboardType,
        operations: NSDragOperation,
        at location: NSPoint
    ) {
        self.init(
            payloads: [payload],
            type: type,
            operations: operations,
            at: location
        )
    }

    /// A drag of an item for each of `payloads`, as `init(payload:)` drags
    /// one.
    @MainActor
    init(
        payloads: [String],
        type: NSPasteboard.PasteboardType,
        operations: NSDragOperation,
        at location: NSPoint
    ) {
        self.location = location
        self.operations = operations
        super.init()
        let items = payloads.map { payload in
            let item = NSPasteboardItem()
            #expect(item.setString(payload, forType: type))
            return item
        }
        pasteboard.clearContents()
        #expect(pasteboard.writeObjects(items))
    }

    /// Drops the drag on the frontmost view of `window` under it that takes a
    /// drop.
    @MainActor
    func drop(in window: NSWindow) throws {
        try #require(try hold(in: window) != [])
        #expect(try letGo(in: window))
    }

    /// Holds the drag over the frontmost view of `window` under it that takes
    /// a drop, and returns what that view would do with it.
    @MainActor
    @discardableResult
    func hold(in window: NSWindow) throws -> NSDragOperation {
        let destination = try destination(in: window)
        _ = destination.draggingEntered(self)
        return try update(in: window)
    }

    /// Sends the view under the drag that `hold` holds the drag's next update,
    /// as AppKit does while the pointer stays over it, and returns what that
    /// view would now do with it.
    @MainActor
    @discardableResult
    func update(in window: NSWindow) throws -> NSDragOperation {
        held = try destination(in: window).draggingUpdated(self)
        return held
    }

    /// Lets go of the drag that `hold` holds, and returns whether the view
    /// under it took the drop. A view that would do nothing with the drag
    /// sees it leave, as AppKit has it.
    @MainActor
    func letGo(in window: NSWindow) throws -> Bool {
        let destination = try destination(in: window)
        guard held != [] else {
            destination.draggingExited(self)
            return false
        }
        guard destination.prepareForDragOperation(self),
            destination.performDragOperation(self)
        else {
            return false
        }
        destination.concludeDragOperation(self)
        return true
    }

    @MainActor
    private func destination(in window: NSWindow) throws -> NSView {
        let content = try #require(window.contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .last { view in
                    !view.registeredDraggedTypes.isEmpty
                        && view.bounds.contains(
                            view.convert(location, from: nil)
                        )
                },
            "no view under the drag takes a drop"
        )
    }

    var draggingDestinationWindow: NSWindow? { nil }
    var draggingSourceOperationMask: NSDragOperation { operations }
    var draggingLocation: NSPoint { location }
    var draggedImageLocation: NSPoint { .zero }
    var draggedImage: NSImage? { nil }
    var draggingPasteboard: NSPasteboard { pasteboard }
    var draggingSource: Any? { nil }
    var draggingSequenceNumber: Int { 0 }
    var draggingFormation: NSDraggingFormation = .default
    var animatesToDestination = false
    var numberOfValidItemsForDrop = 1
    var springLoadingHighlight: NSSpringLoadingHighlight { .none }

    func slideDraggedImage(to _: NSPoint) {}
    func resetSpringLoading() {}
    func enumerateDraggingItems(
        options _: NSDraggingItemEnumerationOptions,
        for _: NSView?,
        classes _: [AnyClass],
        searchOptions _: [NSPasteboard.ReadingOptionKey: Any],
        using _: (NSDraggingItem, Int, UnsafeMutablePointer<ObjCBool>) -> Void
    ) {}
}

extension FakeDrag {
    /// Drags `payload`, a string, to the middle of `target` and drops it on
    /// the view there that takes drops.
    @MainActor
    static func drop(
        _ payload: String,
        on target: AccessibilityTree.Node,
        in window: NSWindow
    ) throws {
        try FakeDrag(
            payload: payload,
            type: .string,
            operations: [.copy, .generic],
            at: HostedInput.point(of: target, in: window, xOffset: 0)
        )
        .drop(in: window)
    }
}
