"""The development team's wildcard iOS provisioning profile ("iOS Team
Provisioning Profile: *"), which Xcode keeps in the home folder of the Mac
that signs with the team, read by path. Only that Mac has the team's signing
identity, so only targets built there use it.
"""

PROFILES = "Library/Developer/Xcode/UserData/Provisioning Profiles"

# The profile's name, as its property list in the signed file states it.
NAME = "<string>iOS Team Provisioning Profile: *</string>"

def _team_provisioning_profile_impl(rctx):
    folder = rctx.path(rctx.getenv("HOME") + "/" + PROFILES)
    rctx.watch_tree(folder)
    found = rctx.execute(
        ["/bin/sh", "-c", 'cd "$1" && grep -l -a -F "$2" -- *.mobileprovision | xargs ls -t | head -n 1', "sh", str(folder), NAME],
    )
    name = found.stdout.strip()
    if found.return_code != 0 or not name:
        rctx.file("BUILD.bazel", 'filegroup(name = "profile", visibility = ["//visibility:public"])\n')
        rctx.file("MISSING", "no team wildcard profile in %s\n" % folder)
        return
    rctx.symlink(folder.get_child(name), "team.mobileprovision")
    rctx.file("BUILD.bazel", 'exports_files(["team.mobileprovision"])\nalias(name = "profile", actual = "team.mobileprovision", visibility = ["//visibility:public"])\n')

team_provisioning_profile = repository_rule(implementation = _team_provisioning_profile_impl)
