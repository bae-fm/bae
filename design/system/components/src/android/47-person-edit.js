  // Android's round main picture in the editor has both the Main chip and an accent ring.
  function androidPictureTile(props) {
    return h(PictureTile, Object.assign({}, props, { platform: 'android', selected: props.round && props.main }));
  }

  // A field of the person editor screen: its label with the source's pop-up, its value as text the person can't type into, and the menu of every source's value (`menu`: loading, loaded, offline), as `MacSourceField` describes.
  function AndroidSourceField(props) { return sourceFieldPhone(androidPersonParts, props); }
  // The person's kept pictures in the editor screen, with Browse sources… and Add picture… under them (`pictures`, `main`).
  function AndroidKeptPictures(props) { return keptPicturesPhone(androidPersonParts, props, androidPictureTile); }
  // The person's other names in the editor screen: each name with Remove, then the field that adds one.
  function AndroidOtherNames(props) { return otherNamesPhone(androidPersonParts, props); }
  // The catalog records the person is linked to, last in the editor screen (`records`, `add`).
  function AndroidLinkedRecords(props) { return linkedRecordsPhone(androidPersonParts, props); }
  // A section label in the editor screen; `language` holds the language control.
  function AndroidEditSection(props) { return editSectionPhone(androidPersonParts, props); }
  // The editor sheet's body: its fields and sections in a column, with room for a source menu to open over it.
  function AndroidEditForm(props) { return editBodyPhone(androidPersonParts, props); }
