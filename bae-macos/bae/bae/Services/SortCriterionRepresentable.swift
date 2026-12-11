import BaeKit
import Foundation

/// A sortable field the pill row can label and enumerate. Its name is a
/// catalog resource, so a field written as a bare literal is still translated.
public protocol SortCriterionField: Hashable, CaseIterable
where AllCases == [Self] {
    var displayName: LocalizedStringResource { get }
}

/// A field+direction criterion the pill row renders and mutates.
public protocol SortCriterionRepresentable: Equatable {
    associatedtype Field: SortCriterionField
    var field: Field { get }
    var direction: BridgeSortDirection { get set }
    init(field: Field, direction: BridgeSortDirection)
}

extension BridgeSortField: SortCriterionField {}
extension BridgeComposerSortField: SortCriterionField {}
extension BridgeArtistSortField: SortCriterionField {}
extension BridgeSortCriterion: SortCriterionRepresentable {}
extension BridgeComposerSortCriterion: SortCriterionRepresentable {}
extension BridgeArtistSortCriterion: SortCriterionRepresentable {}

extension Array where Element: SortCriterionRepresentable {
    /// Re-point the criterion sorting by `field` at `replacement`, keeping its
    /// place and direction; a no-op when `field` is absent or `replacement` is
    /// already used.
    public mutating func replaceField(
        _ field: Element.Field,
        with replacement: Element.Field
    ) {
        guard let index = firstIndex(where: { $0.field == field }),
            !contains(where: { $0.field == replacement })
        else { return }
        self[index] = Element(
            field: replacement,
            direction: self[index].direction
        )
    }
}
