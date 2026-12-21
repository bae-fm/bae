  // A field of the person editor sheet: its label with the source's pop-up, its value as text the person can't type into, and the menu of every source's value (`menu`: loading, loaded, offline), as `MacSourceField` describes.
  function IosSourceField(props) { return sourceFieldPhone(iosPersonParts, props); }
  // The person's kept pictures in the editor sheet, with Browse sources… and Add picture… under them (`pictures`, `main`).
  function IosKeptPictures(props) { return keptPicturesPhone(iosPersonParts, props, IosKeptPictureTile); }
  function IosKeptPictureTile(props) {
    return h(PictureTile, Object.assign({}, props, { platform: 'ios', selected: props.main }));
  }
  // The person's other names in the editor sheet: each name with Remove, then the field that adds one.
  function IosOtherNames(props) { return otherNamesPhone(iosPersonParts, props); }
  // The catalog records the person is linked to, last in the editor sheet (`records`, `add`).
  function IosLinkedRecords(props) { return linkedRecordsPhone(iosPersonParts, props); }
  // A section label in the editor sheet; `language` holds the language control.
  function IosEditSection(props) { return editSectionPhone(iosPersonParts, props); }
  // The editor sheet's body: its fields and sections in a column, with room for a source menu to open over it.
  function IosEditBody(props) { return editBodyPhone(iosPersonParts, props); }
