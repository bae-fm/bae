import AppKit
import Testing

/// A drag of a string over a point of a window, which a view's drop methods
/// read as a drag session.
final class FakeDrag: NSObject, NSDraggingInfo, @unchecked Sendable {
    let pasteboard = NSPasteboard(
        name: NSPasteboard.Name(UUID().uuidString)
    )
    let location: NSPoint
    let operations: NSDragOperation

    /// A drag of `payload` as `type`, whose source allows `operations`, at
    /// `location` in the window.
    @MainActor
    init(
        payload: String,
        type: NSPasteboard.PasteboardType,
        operations: NSDragOperation,
        at location: NSPoint
    ) {
        self.location = location
        self.operations = operations
        super.init()
        pasteboard.declareTypes([type], owner: nil)
        #expect(pasteboard.setString(payload, forType: type))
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
