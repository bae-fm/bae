import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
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
    private var labelFields = PressingListRows<
        BridgeLabelRow, LabelFields, BridgeRawLabelEdit
    >(key: \.label, shown: Self.sentLabel, makeFields: { LabelFields() })
    @State
    private var barcodeFields = PressingListRows<
        BridgeBarcodeRow, CommittedFieldWrites, String
    >(
        key: \.barcode,
        shown: { row in row.fields.unstoredText ?? row.entry.barcode },
        makeFields: { CommittedFieldWrites() }
    )

    /// The writes of one label row's two fields.
    @MainActor
    private struct LabelFields {
        let name = CommittedFieldWrites()
        let catalogNumber = CommittedFieldWrites()
    }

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
                        write: writer.setPressingFact
                    )
                    .valueCell()
                }
                labelRows
                GridRow {
                    rowLabel(String(localized: "Country"))
                    ReleaseAreaPicker(
                        area: values.pressing.facts.area,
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
                        write: writer.setPressingFact
                    )
                    .accessibilityLabel(String(localized: "Status"))
                    .valueCell()
                }
                GridRow {
                    rowLabel(String(localized: "Packaging"))
                    OptionalFactPicker.packaging(
                        values.pressing.facts.packaging,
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
            [labelFields, barcodeFields, writes = writer.listWrites] in
            [
                labelFields.unansweredLists(in: writes),
                barcodeFields.unansweredLists(in: writes),
            ]
            .compactMap(\.self)
        }
        .countsLayout(countsBody)
    }

    /// A field as wide as its value, or as wide as an empty field is, showing
    /// the form's dash. `name` is what assistive technology calls it.
    private func valueText(
        _ text: String,
        name: String,
        writes: CommittedFieldWrites? = nil,
        onCommit: @escaping @MainActor (String) async -> CommitAnswer
    ) -> some View {
        MacInlineField(
            placeholder: FactMenuLabel.emptyMark,
            value: text,
            name: name,
            fitsValue: true,
            role: .body,
            placeholderRole: .emptyMark,
            editingCommands: editingCommands,
            writes: writes,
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
            text,
            name: label
        ) { await writer.setField(field, $0) }
    }
}

/// The rows of the pressing's two lists, its labels and its barcodes, whose
/// fields' kept text each change to a list sends.
extension MacReleaseFields {
    /// One row per label, name beside number, each with its remove button
    /// and the heading on the first. Add is on its own line under the last
    /// row, or beside the heading while there is none.
    @ViewBuilder
    private var labelRows: some View {
        let rows = labelFields.showing(values.pressing.labels)
        if rows.isEmpty {
            GridRow {
                rowLabel(String(localized: "Label"))
                addLabel
            }
        }
        ForEach(rows) { row in
            GridRow {
                rowLabel(
                    row.entry.place.labelled ? String(localized: "Label") : ""
                )
                HStack(spacing: ThemeSpace.compact) {
                    valueText(
                        row.entry.label.name,
                        name: String(localized: "Label"),
                        writes: row.fields.name
                    ) { name in
                        await sendLabels(.edit(row.id) { $0.name = name })
                    }
                    valueText(
                        row.entry.label.catalogNumber,
                        name: String(localized: "Catalog number"),
                        writes: row.fields.catalogNumber
                    ) { number in
                        await sendLabels(
                            .edit(row.id) { $0.catalogNumber = number }
                        )
                    }
                    MacIconButton.remove(row.entry.removalName) {
                        UnansweredCommand.task(counting: commandCount) {
                            await sendLabels(.remove(row.id))
                        }
                    }
                }
            }
            if row.entry.place.addsRow {
                GridRow {
                    rowLabel("")
                    addLabel
                }
            }
        }
    }

    /// Sends the labels as the fields show them, with `change` made to them.
    /// Each change to the list sends it whole: a text core has not stored goes
    /// with the others.
    @discardableResult
    private func sendLabels(
        _ change: PressingListChange<BridgeRawLabelEdit>
    ) async -> CommitAnswer {
        writer.listChanging()
        return await labelFields.send(
            change,
            in: writer.listWrites,
            counting: commandCount,
            entries: { writer.pressing()?.labels },
            write: writer.setLabels
        )
    }

    /// A label row as it is sent: its entry with each text its fields keep.
    private static func sentLabel(
        _ row: PressingListRows<
            BridgeLabelRow, LabelFields, BridgeRawLabelEdit
        >.Row
    ) -> BridgeRawLabelEdit {
        var label = row.entry.label
        if let name = row.fields.name.unstoredText {
            label.name = name
        }
        if let number = row.fields.catalogNumber.unstoredText {
            label.catalogNumber = number
        }
        return label
    }

    private var addLabel: some View {
        Button {
            let blank = BridgeRawLabelEdit(name: "", catalogNumber: "")
            UnansweredCommand.task(counting: commandCount) {
                await sendLabels(.add(blank))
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
        let rows = barcodeFields.showing(values.pressing.barcodes)
        if rows.isEmpty {
            GridRow {
                rowLabel(String(localized: "Barcode"))
                addBarcode
            }
        }
        ForEach(rows) { row in
            GridRow {
                rowLabel(
                    row.entry.place.labelled
                        ? String(localized: "Barcode") : ""
                )
                HStack(spacing: ThemeSpace.compact) {
                    valueText(
                        row.entry.barcode,
                        name: String(localized: "Barcode"),
                        writes: row.fields
                    ) { barcode in
                        await sendBarcodes(.edit(row.id) { $0 = barcode })
                    }
                    MacIconButton.remove(row.entry.barcode) {
                        UnansweredCommand.task(counting: commandCount) {
                            await sendBarcodes(.remove(row.id))
                        }
                    }
                }
            }
            if row.entry.place.addsRow {
                GridRow {
                    rowLabel("")
                    addBarcode
                }
            }
        }
    }

    /// Sends the barcodes as the fields show them, as `sendLabels` sends the
    /// labels.
    @discardableResult
    private func sendBarcodes(
        _ change: PressingListChange<String>
    ) async -> CommitAnswer {
        writer.listChanging()
        return await barcodeFields.send(
            change,
            in: writer.listWrites,
            counting: commandCount,
            entries: { writer.pressing()?.barcodes },
            write: writer.setBarcodes
        )
    }

    private var addBarcode: some View {
        Button {
            UnansweredCommand.task(counting: commandCount) {
                await sendBarcodes(.add(""))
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
