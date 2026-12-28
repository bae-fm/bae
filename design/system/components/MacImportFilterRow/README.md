# MacImportFilterRow

The import list's filter row, between the tabs and the rows.

- The Filter field (`filter`, the text typed), then the narrowed count (`narrowed`, such as 2 of 14) while a filter hides rows, then, once text is typed, Clear filter, the ⓧ button that empties the field.
- Its buttons, each opening what it stands for: the identifying ring (`identifying`, how much of the batch is identified, from 0 to 1, as `MacProgressRing`), importing (`importing`) and scanning folders (`scanning`, the share of the folders the scans listed that they have read, from 0 to 1, as `MacProgressRing`), each shown only while that work runs.
- The ⋯ button that opens sorting, filtering and watched folders, with a dot while a filter is on (`filtered`).

**In the code:** macOS: `MacImportFilterRow` (`apps/bae-macos/bae/Modules/ImportWindow/MacImportFilterRow.swift`), in `MacImportSidebar`.
