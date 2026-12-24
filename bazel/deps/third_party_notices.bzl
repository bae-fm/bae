"""The notices of the third-party code, fonts and glyphs in an app, which its
licenses folder has beside the texts that bundled_licenses.bzl writes.

third_party_notices follows the libraries that an app links, with an aspect, and
writes `bundled/licenses/third-party-notices.txt` (write_third_party_notices.py)
and Rust's notices for its standard library in the target's package. What no
dependency graph shows is a third_party_package or third_party_fonts target
among those libraries. The rule reads sources and downloads and compiles
nothing.
"""

load("@rules_license//rules:providers.bzl", "LicenseInfo", "PackageInfo")
load("@rules_rust//rust:rust_common.bzl", "BuildInfo", "CrateInfo")
load("//bazel:release.bzl", "EDITION", "KIND")
load(":third_party_texts.bzl", "FONTS", "is_licence_file")

_NoticesInfo = provider(
    doc = "The third-party code of a target and the targets it links.",
    fields = {
        "packages": "depset[struct]: the third-party packages",
        "unknown": "depset[str]: the targets of other repositories that no case covers",
    },
)

# The attributes that name the targets whose code a target's code links.
_LINKED = ["deps", "exports", "library", "runtime_deps"]

_CRATE_REPOSITORY = "rules_rust++crate+"
_SWIFT_REPOSITORY = "rules_swift_package_manager++swift_deps+swiftpkg_"

# Repositories whose targets give a build what no app carries: the Android SDK's
# jar is the platform's own classes, which the phone has.
_UNPACKAGED_REPOSITORIES = ["+android_sdk+android_sdk"]

def _info(packages = [], unknown = [], children = []):
    return _NoticesInfo(
        packages = depset(packages, transitive = [child.packages for child in children]),
        unknown = depset(unknown, transitive = [child.unknown for child in children]),
    )

def _targets(ctx, attribute):
    value = getattr(ctx.rule.attr, attribute, None)
    if value == None:
        return []
    return value if type(value) == "list" else [value]

def _tag(ctx, prefix):
    values = [tag[len(prefix):] for tag in ctx.rule.attr.tags if tag.startswith(prefix)]
    return values[0] if values else None

def _file_entry(file, root):
    """A file by its path below its package's folder, `root`."""
    return (file.path.removeprefix(root + "/"), file)

def _crate(target, ctx):
    root = target.label.workspace_root
    files = [_file_entry(file, root) for file in getattr(ctx.rule.files, "compile_data", [])]
    return struct(
        kind = "crate",
        hub = target.label.workspace_name.removeprefix(_CRATE_REPOSITORY).split("__")[0],
        name = _tag(ctx, "crate-name="),
        version = ctx.rule.attr.version,
        files = tuple([
            entry
            for entry in files
            # Cargo.toml names the authors, whom some rows name in a text.
            if entry[0] == "Cargo.toml" or is_licence_file(entry[0])
        ]),
    )

def _swift_package(target, ctx):
    """The package of a Swift target, from the licence and package information
    that are its package's default metadata."""
    metadata = ctx.rule.attr.package_metadata
    licences = [dep[LicenseInfo] for dep in metadata if LicenseInfo in dep]
    infos = [dep[PackageInfo] for dep in metadata if PackageInfo in dep]
    if len(licences) != 1 or len(infos) != 1:
        fail("%s names no licence text and package information" % target.label)
    return struct(
        kind = "swift",
        repository = target.label.workspace_name.removeprefix(_SWIFT_REPOSITORY),
        name = infos[0].package_name,
        version = infos[0].package_version,
        source = infos[0].package_url,
        files = (_file_entry(licences[0].license_text, target.label.workspace_root),),
    )

def _java_archives(ctx):
    """The .aar and .jar files that the target imports: an aar_import's `aar`,
    a jvm_import's `jar` and a java_import's `jars`."""
    return [
        file
        for attribute in ["aar", "jar", "jars"]
        for file in getattr(ctx.rule.files, attribute, [])
    ]

def _java_packages(target, ctx):
    """The package of each archive that the target imports, and the target
    when no case covers its archive."""
    coordinates = _tag(ctx, "maven_coordinates=")
    packages = []
    unknown = []
    for archive in _java_archives(ctx):
        repository = archive.owner.workspace_name
        if coordinates:
            packages.append(struct(
                kind = "maven",
                coordinates = coordinates.removesuffix("@aar"),
                source = _tag(ctx, "maven_url="),
                files = ((archive.basename, archive),),
            ))
        elif repository and not repository.startswith(_CRATE_REPOSITORY):
            # bae's own archives are built here, and a crate's archive is under
            # its crate's notice.
            unknown.append(str(target.label))
    return packages, unknown

def _aspect_impl(target, ctx):
    # third_party_package and third_party_fonts state their packages.
    if _NoticesInfo in target:
        return []
    # A build script and a procedural macro run in the compiler, and so does
    # what they link.
    if BuildInfo in target and CrateInfo not in target:
        return [_info()]
    if CrateInfo in target and target[CrateInfo].type == "proc-macro":
        return [_info()]

    children = [
        dep[_NoticesInfo]
        for attribute in _LINKED
        for dep in _targets(ctx, attribute)
        if _NoticesInfo in dep
    ]
    repository = target.label.workspace_name
    packages = []
    unknown = []
    if repository in _UNPACKAGED_REPOSITORIES:
        pass
    elif _java_archives(ctx):
        packages, unknown = _java_packages(target, ctx)
    elif not repository:
        pass  # bae's own code.
    elif CrateInfo in target and repository.startswith(_CRATE_REPOSITORY):
        packages = [_crate(target, ctx)]
    elif repository.startswith(_SWIFT_REPOSITORY):
        packages = [_swift_package(target, ctx)]
    else:
        unknown = [str(target.label)]
    return [_info(packages, unknown, children)]

_notices_aspect = aspect(
    implementation = _aspect_impl,
    attr_aspects = _LINKED,
)

def _third_party_notices_impl(ctx):
    infos = [library[_NoticesInfo] for library in ctx.attr.libraries]
    unknown = depset(transitive = [info.unknown for info in infos]).to_list()
    if unknown:
        fail("third_party_notices cannot tell what these are: %s" % ", ".join(unknown))
    packages = depset(transitive = [info.packages for info in infos]).to_list()

    files = []
    entries = []
    for package in packages:
        entry = {
            key: getattr(package, key)
            for key in dir(package)
            if key not in ["files", "comments", "to_json", "to_proto"]
        }
        entry["files"] = [[path, file.path] for path, file in package.files]
        entry["comments"] = {file.path: words for file, words in getattr(package, "comments", ())}
        entries.append(entry)
        files += [file for _, file in package.files]

    out = ctx.actions.declare_file("bundled/licenses/third-party-notices.txt")
    rust = ctx.actions.declare_file("bundled/licenses/rust-standard-library.html")
    ctx.actions.symlink(output = rust, target_file = ctx.file._rust_standard_library)

    manifest = ctx.actions.declare_file(ctx.label.name + "_manifest.json")
    ctx.actions.write(manifest, json.encode({
        "locks": {hub: lock.files.to_list()[0].path for lock, hub in ctx.attr._locks.items()},
        "packages": entries,
    }))

    args = ctx.actions.args()
    args.add(ctx.file._writer)
    args.add("--manifest", manifest)
    args.add("--table", ctx.file._table)
    args.add("--out", out)
    args.add_all("--downloads", ctx.files._downloads)

    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = python,
        arguments = [args],
        inputs = depset(
            [ctx.file._writer, ctx.file._bundled_writer, ctx.file._table, manifest] +
            ctx.files._locks + ctx.files._downloads + files,
            transitive = [ctx.attr._python[DefaultInfo].default_runfiles.files],
        ),
        outputs = [out],
        mnemonic = "ThirdPartyNotices",
        progress_message = "Writing the third-party notices of %{label}",
    )
    return [DefaultInfo(files = depset([out, rust]))]

third_party_notices = rule(
    implementation = _third_party_notices_impl,
    attrs = {
        "libraries": attr.label_list(
            aspects = [_notices_aspect],
            doc = "The libraries that the app links, and its third_party_package and third_party_fonts targets.",
            mandatory = True,
        ),
        "_bundled_writer": attr.label(
            default = "//bazel/deps:write_bundled_licenses.py",
            allow_single_file = True,
        ),
        "_downloads": attr.label(
            default = "@android_dist_sources//:third_party_texts",
            allow_files = True,
        ),
        "_locks": attr.label_keyed_string_dict(
            default = {
                "//bazel/bridge-crates:cargo-bazel-lock.json": "crates_bridge",
                "//bazel/dev-crates:cargo-bazel-lock.json": "crates",
                "//bazel/motion-crates:cargo-bazel-lock.json": "crates_motion",
            },
            allow_files = True,
        ),
        "_python": attr.label(
            default = "@rules_python//python:current_py_toolchain",
            cfg = "exec",
        ),
        "_rust_standard_library": attr.label(
            default = "//bazel/rust:copyright_library",
            allow_single_file = True,
            cfg = "exec",
        ),
        "_table": attr.label(
            default = "//bazel/deps:third_party_texts.bzl",
            allow_single_file = True,
        ),
        "_writer": attr.label(
            default = "//bazel/deps:write_third_party_notices.py",
            allow_single_file = True,
        ),
    },
)

def _third_party_package_impl(ctx):
    return [_info([struct(
        kind = "entry",
        name = ctx.attr.package,
        version = ctx.attr.version,
        licence = ctx.attr.licence,
        source = ctx.attr.source,
        changed = ctx.attr.changed,
        files = tuple([(file.short_path, file) for file in ctx.files.texts]),
        comments = tuple([
            (target.files.to_list()[0], words)
            for target, words in ctx.attr.comments.items()
        ]),
    )])]

third_party_package = rule(
    doc = """A package that no dependency graph shows, for the libraries of a
third_party_notices target.""",
    implementation = _third_party_package_impl,
    attrs = {
        "changed": attr.bool(doc = "Whether bae changed the package, as with a patch."),
        "comments": attr.label_keyed_string_dict(
            allow_files = True,
            doc = "A file of `texts` whose text is its one C comment with these words.",
        ),
        "licence": attr.string(mandatory = True),
        "package": attr.string(mandatory = True),
        "source": attr.string(mandatory = True),
        "texts": attr.label_list(allow_files = True),
        "version": attr.string(),
    },
)

def _third_party_fonts_impl(ctx):
    licences = {file.basename: file for file in ctx.files.licences}
    packages = []
    for font in ctx.files.fonts:
        family = font.basename.removesuffix("." + font.extension).removesuffix("-Italic")
        text = licences.get(family + "-LICENSE")
        if text == None:
            fail("%s has no %s-LICENSE beside it" % (font.basename, family))
        if family not in FONTS:
            fail("%s has no row in FONTS (bazel/deps/third_party_texts.bzl)" % family)
        licence, source = FONTS[family]
        packages.append(struct(
            kind = "entry",
            name = family,
            version = "",
            licence = licence,
            source = source,
            changed = False,
            files = ((text.basename, text),),
            comments = (),
        ))
    return [_info(packages)]

third_party_fonts = rule(
    doc = "The fonts that an app embeds, each with the licence text beside it.",
    implementation = _third_party_fonts_impl,
    attrs = {
        "fonts": attr.label_list(allow_files = True, mandatory = True),
        "licences": attr.label_list(allow_files = True, mandatory = True),
    },
)

# The settings that pick an app's crates and libraries.
_PLATFORMS = "//command_line_option:platforms"
_BRIDGE = "//bazel/config:bridge"
_RUST_EXEC = "//bazel/rust:rust_exec"

def _releases_transition_impl(settings, attr):
    return {
        edition: {
            _BRIDGE: bridge or settings[_BRIDGE],
            _PLATFORMS: [str(attr.platform)],
            _RUST_EXEC: attr.rust_exec or settings[_RUST_EXEC],
            EDITION: edition,
            KIND: "release",
        }
        for edition, bridge in attr.editions.items()
    }

# A split over the editions, each with the settings of its release but the
# compiler's: the notices compile nothing.
_releases_transition = transition(
    implementation = _releases_transition_impl,
    inputs = [_BRIDGE, _RUST_EXEC],
    outputs = [_BRIDGE, _PLATFORMS, _RUST_EXEC, EDITION, KIND],
)

def _third_party_notices_test_impl(ctx):
    # Each edition's file has a path of its own, under the edition's name.
    files = []
    for edition, target in ctx.split_attr.notices.items():
        for file in target[DefaultInfo].files.to_list():
            link = ctx.actions.declare_file("%s/%s/%s" % (ctx.label.name, edition, file.basename))
            ctx.actions.symlink(output = link, target_file = file)
            files.append(link)

    # The build of the notices is the check.
    script = ctx.actions.declare_file(ctx.label.name + ".sh")
    ctx.actions.write(script, "#!/bin/sh\n", is_executable = True)
    return [DefaultInfo(executable = script, runfiles = ctx.runfiles(files = files))]

third_party_notices_test = rule(
    doc = """Builds an app's notices as each edition's release has them, so a
dependency with no licence text fails bae's checks before a release does.""",
    implementation = _third_party_notices_test_impl,
    test = True,
    attrs = {
        "editions": attr.string_dict(
            doc = "Each edition, with the //bazel/config:bridge configuration that its release sets, or \"\" when the app's own rules set it.",
            default = {"bae": "", "baeium": ""},
        ),
        "notices": attr.label(
            doc = "The app's third_party_notices target.",
            cfg = _releases_transition,
            mandatory = True,
        ),
        "platform": attr.label(
            doc = "The platform of the app's release.",
            mandatory = True,
        ),
        "rust_exec": attr.string(
            doc = "The //bazel/rust:rust_exec whose toolchains have the platform, or \"\" for the command's.",
        ),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
