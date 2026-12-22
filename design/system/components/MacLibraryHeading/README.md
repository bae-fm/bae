# MacLibraryHeading

The Library's heading, above what the Library shows.

- `view`: the view's name as a menu (Albums, Artists, Composers), 46pt at the top of the list and 22pt once scrolled (`collapsed`). Sort controls go in its children, on the right.
- `back`: Back (`MacBackButton`), named Back to and where it goes back to, first in the heading. While a person picked in the Artists or Composers list shows beside the list, Back comes before the view's name and goes back to the list (`artists`, `composers`). While a person's or a work's page opened in place fills the Library (`MacLibraryPage`), the heading holds Back alone, with no view and no sort controls, and Back goes back to where the person came from, such as the album (its title).

**In the code:** macOS: `MacLibraryHeading` (`apps/bae-macos/bae/Modules/AlbumGrid/MacLibraryHeading.swift`), whose view name is the `MacLibraryHeadingViewMenu` button. Over the pages other than the album grid, `MacLibraryHeadingContainer` (`apps/bae-macos/bae/Modules/LibraryKit/PageHeading/MacLibraryHeadingContainer.swift`) reads the stores for it.
