import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import SwiftUI

/// The dropdown for picking several things and adding new ones: the rows of
/// what is picked, each ending in ✕, the sections of rows the person may pick
/// instead (each with its own label), a Search label over the search field,
/// what the search found, a line saying what the search could not ask, and an
/// Add row last. Every slot draws only the rows
/// its caller gives it, and the Add row only has words while there is
/// something to add.
///
/// The found rows are built as they come near the view. Once the person has
/// scrolled them, rows that come or go above the view leave the top row where
/// it was, as long as the caller marks each row `keptRow`, gives it the same
/// id from one value to the next and changes `foundRevision`. When
/// `foundList` names another list, its rows show from the first one.
///
/// It is the content of a `macPopover` that hangs from the middle of the
/// bottom of what opens it. Its padding above the first row equals its
/// padding under the last line, and the labels, the note and the Add row
/// start where the rows' pictures start.
public struct MacPickList<
    FoundRevision: Equatable,
    Picked: View,
    Suggested: View,
    Found: View
>: View {
    @CountsBody(MacPickList.self)
    private var countsBody

    /// The dropdown's width.
    static var width: CGFloat { 360 }
    /// The tallest the found rows draw before they scroll.
    static var foundHeight: CGFloat { 280 }

    @Binding
    var query: String
    let placeholder: LocalizedStringResource
    /// What assistive technology calls the search field.
    let fieldLabel: LocalizedStringKey
    /// One line after the found rows, where more of them would be: what the
    /// search could not ask; `nil` for none.
    let note: String?
    /// The Add row's words, or `nil` for no Add row.
    let add: String?
    let onAdd: @MainActor () -> Void
    /// The list the found rows are of; nil while they are of none.
    let foundList: @MainActor () -> LoadEpoch?
    /// The list that reads the found rows, which is told whether they keep
    /// their top row; nil for rows that no list reads.
    let foundRows: @MainActor () -> (any TopRowKeeping)?
    /// Changes when the found rows change.
    let foundRevision: @MainActor () -> FoundRevision
    @ViewBuilder
    let picked: Picked
    @ViewBuilder
    let suggested: Suggested
    @ViewBuilder
    let found: Found

    public init(
        query: Binding<String>,
        placeholder: LocalizedStringResource,
        fieldLabel: LocalizedStringKey,
        note: String?,
        add: String?,
        onAdd: @escaping @MainActor () -> Void,
        foundList: @escaping @MainActor () -> LoadEpoch?,
        foundRows: @escaping @MainActor () -> (any TopRowKeeping)? = { nil },
        foundRevision: @escaping @MainActor () -> FoundRevision,
        @ViewBuilder picked: () -> Picked,
        @ViewBuilder suggested: () -> Suggested,
        @ViewBuilder found: () -> Found
    ) {
        _query = query
        self.placeholder = placeholder
        self.fieldLabel = fieldLabel
        self.note = note
        self.add = add
        self.onAdd = onAdd
        self.foundList = foundList
        self.foundRows = foundRows
        self.foundRevision = foundRevision
        self.picked = picked()
        self.suggested = suggested()
        self.found = found()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            picked
            suggested
            MacSearchSection("Search")
            BoxedField(placeholder: placeholder, text: $query)
                .accessibilityLabel(Text(fieldLabel))
                .padding(.horizontal, ThemeSpace.related)
                .onFieldSubmit(onAdd)
            ContentSizedScrollView(maxHeight: Self.foundHeight) {
                LazyVStack(alignment: .leading, spacing: 0) {
                    found
                }
                .scrollTargetLayout()
            }
            .keepsTopRow(
                list: foundList,
                reading: foundRows,
                revision: foundRevision
            )
            if let note {
                Text(verbatim: note)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                    .padding(ThemeSpace.related)
            }
            if let add {
                Button(action: onAdd) {
                    AddEntryLabel(words: add)
                }
                .buttonStyle(.accentPlain)
                .padding(.horizontal, ThemeSpace.related)
                .padding(.top, ThemeSpace.related)
            }
        }
        .padding(ThemeSpace.related)
        .frame(width: Self.width, alignment: .leading)
        .countsLayout(countsBody)
    }
}
