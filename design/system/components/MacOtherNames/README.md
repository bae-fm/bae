# MacOtherNames

The names a person's credits print other than their own, in the editor: each name as a field with Remove after it, then a field that adds a name with Add, off until the field holds one (`value`). Renaming a name or removing it changes every credit that prints it: renamed, they print the new name; removed, the person's own.

**In the code:** macOS: `MacOtherNames` (`apps/bae-macos/bae/Modules/LibraryBrowse/MacOtherNames.swift`), in `MacLibraryPersonEdit`; renames, removals and added names go in the editor's one Save.
