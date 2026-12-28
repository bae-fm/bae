# MacIdentifyBar

The release editor's top row, in both of its action rows (`actions`).

- Identify, then Automatic, Search and the ⋯ button that opens the Metadata menu, in both rows.
- When the pane is too narrow for the whole row, the right-hand group (the destination and Import or Save) wraps onto a second line, at the right.
- `actions` `import`: at the right, where the import goes (`to`: This Mac or Cloud) when the library has cloud storage (`cloud`), then Import, or Retry import after an import failed (`retry`). A folder with nothing to import (`blank`) shows no Import.
- `actions` `save`: Cancel and Save. Cancel stays disabled until the person changes the release (`changed`). When a save measures the release's audio, a ring before the buttons fills with the share measured (`measured`, 0 to 1), and its arc turns while the save reads the sheets. When the save reads an audio file first, `reading` shows the filename beside the ring. The editor disables the buttons and the Metadata menu until the save ends, and while it reads a picked release before it applies it (`applying`).

**In the code:** macOS: `MacIdentifyBar` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacIdentifyBar.swift`), in `MacReleaseEditor`.
