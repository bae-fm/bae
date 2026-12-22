# MacLinkedRecords

The catalog records a person is linked to, last in the editor under Linked to: a chip for each record with its catalog's id, which opens the record's catalog page, then Link <catalog>… for a catalog the person has no record in yet (`add`; a person links at most one record in each catalog), and a line that says a wrong link comes from a release's credit, to be fixed on Discogs or MusicBrainz. A linked record cannot be removed here.

**In the code:** macOS: `MacLinkedRecords` (`apps/bae-macos/bae/Modules/LibraryBrowse/MacLinkedRecords.swift`), in `MacLibraryPersonEdit`, with Link <catalog>… for a catalog with no record.
