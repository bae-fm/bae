/// The sort row's pills and the fields its menus can offer.
public struct SortCriterionChoices<Criterion: SortCriterionRepresentable> {
    public struct Pill {
        public let criterion: Criterion
        public let takenFields: Set<Criterion.Field>
    }

    public let pills: [Pill]
    public let availableFields: [Criterion.Field]
    public var canRemove: Bool { pills.count > 1 }

    public init(criteria: [Criterion]) {
        let used = Set(criteria.map(\.field))
        pills = criteria.map {
            Pill(criterion: $0, takenFields: used.subtracting([$0.field]))
        }
        availableFields = Criterion.Field.allCases.filter { !used.contains($0) }
    }
}
