# Samples of the vendors' attestations

The unit tests check these files, which real phones and the vendors made:

- `apple-attestation.cbor` and `apple-assertion.cbor`: an iPhone's App Attest
  statement and a later signature of the same key, from a development build of a
  sample app. Vincent Haupert publishes both, under the Apache License 2.0, in
  [devicecheck-appattest](https://github.com/veehaitch/devicecheck-appattest)
  (`src/test/resources/ios-14.4.yaml`).
- `apple-root.pem`: the root of App Attest, from
  [Apple](https://www.apple.com/certificateauthority/Apple_App_Attestation_Root_CA.pem).
- `android-rsa-root.pem`, `android-p384-root.pem`, `android-factory.pem` and
  `android-unlocked.pem`: the certificate chains of keys in Android phones.
  Google publishes them, under the Apache License 2.0, in
  [keyattestation](https://github.com/android/keyattestation) (in `testdata`:
  `caiman/sdk36/TEE_EC_RKP`, `tegu/sdk36/TEE_EC_2026_ROOT`,
  `sony-xperia10-iii/sdk33/TEE_EC` and `walleye/sdk27/TEE_EC_NONE`).
- `google-roots.json`: the roots that Google publishes at
  <https://android.googleapis.com/attestation/root>.
