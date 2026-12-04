# IosLinkedRecords

The catalog records a person is linked to, last in the editor on iOS: a chip for each record, which opens the record's catalog page, then Link <catalog>… for a catalog the person has no record in yet (`add`; a person links at most one record in each catalog), and a line that says a wrong link comes from a release's credit. A linked record cannot be removed here.

**In the code:** iOS: `IosLinkedRecords` (`bae-ios/bae/bae/Components/IosLinkedRecords.swift`). Link <catalog>… opens nothing yet: the catalog search is not built on iOS, so the button says so.
