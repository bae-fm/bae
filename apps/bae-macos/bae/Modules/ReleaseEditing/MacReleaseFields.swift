import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Combine
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// The editable release facts under a ruled Release header. Two are equal
/// when they show the same pressing and offers for the same edits.
/// The writer names the release alone, and each row's action is made from
/// the pressing, so they stay out of the comparison.
struct MacReleaseFields: View, @MainActor Equatable {
    @CountsBody(MacReleaseFields.self)
    private var countsBody

    @Environment(\.commandCount)
    private var commandCount

    let values: BridgeRawReleaseEdit
    /// The media and details the pressing's Add menus offer, as core's read
    /// hands them beside `values`.
    let pressingOffers: BridgePressingOffers
    let writer: ReleaseFieldWriter
    let editingCommands: EditingCommitCommands

    @State
    private var labelChanges = PressingListChanges()
    @State
    private var barcodeChanges = PressingListChanges()
    /// The id of each label or barcode row the person removes, at the press.
    @State
    private var removals = PassthroughSubject<String, Never>()

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.values.pressing == rhs.values.pressing
            && lhs.pressingOffers == rhs.pressingOffers
            && lhs.editingCommands === rhs.editingCommands
    }

    static let labelWidth: CGFloat = 64
    static let labelGap = ThemeSpace.group
    /// Between one row and the next.
    static let rowSpacing = ThemeSpace.compact
    /// The least height of a row: the inline fields are 22 points tall.
    static let rowHeight: CGFloat = 24
    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            MacFormHeading(title: String(localized: "Release"))
            // Each row's label sits on the baseline of its value's first
            // line, as the boards draw it, whatever the value's height.
            Grid(
                alignment: Alignment(
                    horizontal: .leading,
                    vertical: .firstTextBaseline
                ),
                horizontalSpacing: Self.labelGap,
                verticalSpacing: Self.rowSpacing
            ) {
                GridRow {
                    field(
                        .pressingYear,
                        label: String(localized: "Year"),
                        text: values.pressing.year
                    )
                }
                GridRow {
                    rowLabel(localizedCoreString("core.release.media"))
                    MediaCountsEditor(
                        media: values.pressing.facts.media,
                        isEmpty: values.pressing.mediaIsEmpty,
                        offered: pressingOffers.media,
                        changeTasks: writer.changeTasks,
                        write: writer.setPressingFact
                    )
                    .valueCell()
                }
                labelRows
                GridRow {
                    rowLabel(String(localized: "Country"))
                    ReleaseAreaPicker(
                        area: values.pressing.facts.area,
                        changeTasks: writer.changeTasks,
                        write: writer.setPressingFact
                    )
                    .accessibilityLabel(String(localized: "Country"))
                    .valueCell()
                }
                barcodeRows
                GridRow {
                    rowLabel(String(localized: "Status"))
                    OptionalFactPicker.status(
                        values.pressing.facts.status,
                        changeTasks: writer.changeTasks,
                        write: writer.setPressingFact
                    )
                    .accessibilityLabel(String(localized: "Status"))
                    .valueCell()
                }
                GridRow {
                    rowLabel(String(localized: "Packaging"))
                    OptionalFactPicker.packaging(
                        values.pressing.facts.packaging,
                        changeTasks: writer.changeTasks,
                        write: writer.setPressingFact
                    )
                    .accessibilityLabel(String(localized: "Packaging"))
                    .valueCell()
                }
                GridRow {
                    rowLabel(String(localized: "Details"))
                    DiscogsDetailsEditor(
                        details: values.pressing.facts.discogsDetails,
                        isEmpty: values.pressing.discogsDetailsAreEmpty,
                        offered: pressingOffers.discogsDetails,
                        changeTasks: writer.changeTasks,
                        write: writer.setPressingFact
                    )
                    .valueCell()
                }
            }
        }
        // The section, like the identity block over it, is one group to
        // VoiceOver, which orders what a group holds by where each thing
        // sits. In one list with the cover, which stands beside several
        // lines, and the card's notices, a row's controls can read out of
        // order.
        .accessibilityElement(children: .contain)
        .finishesWrites(of: editingCommands) {
            [labelChanges, barcodeChanges, writes = writer.listWrites] in
            [
                labelChanges.unanswered(in: writes),
                barcodeChanges.unanswered(in: writes),
            ]
            .compactMap(\.self)
        }
        .countsLayout(countsBody)
    }

    /// A field as wide as its value, or as wide as an empty field is, showing
    /// the form's dash. `name` is what assistive technology calls it.
    private func valueText(
        _ writes: ReleaseText,
        _ text: String,
        name: String,
        removal: AnyPublisher<Void, Never>? = nil,
        onCommit: @escaping @MainActor (String) async -> CommitAnswer
    ) -> some View {
        ReleaseTextField(
            writes: writes,
            value: text,
            name: name,
            placeholder: FactMenuLabel.emptyMark,
            placeholderRole: .emptyMark,
            editingCommands: editingCommands,
            removal: removal,
            changeTasks: writer.changeTasks,
            onCommit: onCommit
        )
        .valueCell()
    }

    /// A row's label, right-aligned in its column.
    private func rowLabel(_ label: String) -> some View {
        Text(label)
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .lineLimit(1)
            .frame(width: Self.labelWidth, alignment: .trailing)
    }

    /// One row: the label right-aligned in its column, then the field.
    @ViewBuilder
    private func field(
        _ field: BridgeCandidateEditField,
        label: String,
        text: String
    ) -> some View {
        rowLabel(label)
        valueText(
            .fact(field),
            text,
            name: label
        ) { await writer.setField(field, $0) }
    }
}

/// The rows of the pressing's two lists, its labels and its barcodes, each of
/// whose changes is sent on its own.
extension MacReleaseFields {
    /// One row per label, name beside number, each with its remove button
    /// and the heading on the first. Add is on its own line under the last
    /// row, or beside the heading while there is none.
    @ViewBuilder
    private var labelRows: some View {
        let rows = values.pressing.labels
        if rows.isEmpty {
            GridRow {
                rowLabel(String(localized: "Label"))
                addLabel
            }
        }
        ForEach(rows, id: \.label.id) { row in
            let id = row.label.id
            GridRow {
                rowLabel(
                    row.place.labelled ? String(localized: "Label") : ""
                )
                HStack(spacing: ThemeSpace.compact) {
                    valueText(
                        .labelName(id: id),
                        row.label.name,
                        name: String(localized: "Label"),
                        removal: removal(of: id)
                    ) { name in
                        await sendLabel(.name(id: id, name: name))
                    }
                    valueText(
                        .catalogNumber(labelId: id),
                        row.label.catalogNumber,
                        name: String(localized: "Catalog number"),
                        removal: removal(of: id)
                    ) { number in
                        await sendLabel(
                            .catalogNumber(id: id, catalogNumber: number)
                        )
                    }
                    MacIconButton.remove(row.removalName) {
                        removeRow(id) {
                            await sendLabel(.remove(id: id))
                        }
                    }
                }
            }
            if row.place.addsRow {
                GridRow {
                    rowLabel("")
                    addLabel
                }
            }
        }
    }

    /// A value at each press that removes the row `id`.
    private func removal(of id: String) -> AnyPublisher<Void, Never> {
        removals.filter { $0 == id }.map { _ in }.eraseToAnyPublisher()
    }

    /// Runs `remove`, the removal of the row `id`, after the text typed in the
    /// row's field with the focus is sent: core refuses text for a row that is
    /// gone.
    private func removeRow(
        _ id: String,
        _ remove: @escaping @MainActor () async -> CommitAnswer
    ) {
        writer.changeTasks.start(counting: commandCount) {
            removals.send(id)
            // Tasks whose closures name the main actor, as those of
            // `UnansweredCommand.task` do, start in the order they are made, so
            // the removal's starts after that of the field's write, made above.
            writer.changeTasks.start(counting: commandCount) {
                _ = await remove()
            }
        }
    }

    @discardableResult
    private func sendLabel(_ change: BridgeLabelChange) async -> CommitAnswer {
        await labelChanges.send(
            through: writer,
            counting: commandCount,
            write: { await writer.changeLabels([change]) }
        )
    }

    private var addLabel: some View {
        Button {
            writer.changeTasks.start(counting: commandCount) {
                await sendLabel(.add)
            }
        } label: {
            AddEntryLabel(words: String(localized: "Add label"))
        }
        .buttonStyle(.accentPlain)
        .valueCell()
    }

    /// One row per barcode, each with its remove button and the heading on
    /// the first. Add is on its own line under the last row, or beside the
    /// heading while there is none.
    @ViewBuilder
    private var barcodeRows: some View {
        let rows = values.pressing.barcodes
        if rows.isEmpty {
            GridRow {
                rowLabel(String(localized: "Barcode"))
                addBarcode
            }
        }
        ForEach(rows, id: \.barcode.id) { row in
            let id = row.barcode.id
            GridRow {
                rowLabel(
                    row.place.labelled ? String(localized: "Barcode") : ""
                )
                HStack(spacing: ThemeSpace.compact) {
                    valueText(
                        .barcode(id: id),
                        row.barcode.code,
                        name: String(localized: "Barcode"),
                        removal: removal(of: id)
                    ) { code in
                        await sendBarcode(.code(id: id, code: code))
                    }
                    MacIconButton.remove(row.barcode.code) {
                        removeRow(id) {
                            await sendBarcode(.remove(id: id))
                        }
                    }
                }
            }
            if row.place.addsRow {
                GridRow {
                    rowLabel("")
                    addBarcode
                }
            }
        }
    }

    @discardableResult
    private func sendBarcode(
        _ change: BridgeBarcodeChange
    ) async -> CommitAnswer {
        await barcodeChanges.send(
            through: writer,
            counting: commandCount,
            write: { await writer.changeBarcodes([change]) }
        )
    }

    private var addBarcode: some View {
        Button {
            writer.changeTasks.start(counting: commandCount) {
                await sendBarcode(.add)
            }
        } label: {
            AddEntryLabel(words: String(localized: "Add barcode"))
        }
        .buttonStyle(.accentPlain)
        .valueCell()
    }
}

extension View {
    /// A release field's value, in a cell at least as tall as a row of the
    /// grid, leading-aligned.
    fileprivate func valueCell() -> some View {
        frame(minHeight: MacReleaseFields.rowHeight, alignment: .leading)
    }
}
