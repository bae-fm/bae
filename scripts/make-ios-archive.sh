#!/usr/bin/env bash
# Make the Xcode archive of an iPhone app that Bazel built unsigned, which
# `xcodebuild -exportArchive` signs for App Store Connect and sends to it.
#
# The app in the archive has an ad hoc signature that carries its entitlements:
# the export reads them from there to pick the provisioning profile.
# Usage: make-ios-archive.sh APP DSYMS_FOLDER ENTITLEMENTS TEAM_ID ARCHIVE
set -euo pipefail

app="$1" dsyms="$2" entitlements="$3" team="$4" archive="$5"
name="$(basename "$app")"
plist() { /usr/libexec/PlistBuddy -c "Print :$1" "$app/Info.plist"; }
bundle_id="$(plist CFBundleIdentifier)"

rm -rf "$archive"
mkdir -p "$archive/Products/Applications" "$archive/dSYMs"
cp -R "$app" "$archive/Products/Applications/"
cp -R "$dsyms"/*.dSYM "$archive/dSYMs/"

expanded="$(mktemp)"
trap 'rm -f "$expanded"' EXIT
sed "s/\$(AppIdentifierPrefix)/$team./" "$entitlements" > "$expanded"
/usr/libexec/PlistBuddy \
    -c "Add :application-identifier string $team.$bundle_id" \
    -c "Add :com.apple.developer.team-identifier string $team" "$expanded"

archived="$archive/Products/Applications/$name"
if [[ -d "$archived/Frameworks" ]]; then
    find "$archived/Frameworks" -maxdepth 1 -mindepth 1 -exec codesign --force --sign - {} \;
fi
codesign --force --sign - --entitlements "$expanded" --generate-entitlement-der "$archived"
codesign --verify --strict "$archived"

cat > "$archive/Info.plist" << PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>ApplicationProperties</key>
	<dict>
		<key>ApplicationPath</key>
		<string>Applications/$name</string>
		<key>Architectures</key>
		<array>
			<string>arm64</string>
		</array>
		<key>CFBundleIdentifier</key>
		<string>$bundle_id</string>
		<key>CFBundleShortVersionString</key>
		<string>$(plist CFBundleShortVersionString)</string>
		<key>CFBundleVersion</key>
		<string>$(plist CFBundleVersion)</string>
		<key>Team</key>
		<string>$team</string>
	</dict>
	<key>ArchiveVersion</key>
	<integer>2</integer>
	<key>CreationDate</key>
	<date>$(date -u +%Y-%m-%dT%H:%M:%SZ)</date>
	<key>Name</key>
	<string>${name%.app}</string>
	<key>SchemeName</key>
	<string>${name%.app}</string>
</dict>
</plist>
PLIST
plutil -lint "$archive/Info.plist"
