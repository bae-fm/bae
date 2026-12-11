"""A file of a git crate's repository, at the revision a Cargo.lock pins.

crate_universe keeps only the files a crate's manifest includes, so a file
outside them, such as the AAR beside rustls-platform-verifier-android's
sources, comes from the crate's GitHub repository at the locked revision. The
revision is the file's checksum: Cargo.lock names it once, and moving it moves
the file.
"""

def _locked_source(text, crate):
    """The source of the one package named crate in a Cargo.lock."""
    sources = []
    for block in text.split("[[package]]")[1:]:
        fields = {}
        for line in block.strip().split("\n"):
            if " = " in line:
                key, value = line.split(" = ", 1)
                fields[key.strip()] = value.strip().strip('"')
        if fields.get("name") == crate:
            sources.append(fields.get("source", ""))
    if len(sources) != 1:
        fail("Cargo.lock must lock one %s; found %d" % (crate, len(sources)))
    return sources[0]

def _crate_git_file_impl(rctx):
    source = _locked_source(rctx.read(rctx.attr.cargo_lock), rctx.attr.crate)

    # git+https://github.com/<owner>/<repo>?rev=<rev>#<commit>
    prefix = "git+https://github.com/"
    if not source.startswith(prefix) or "#" not in source:
        fail("%s's locked source is not a GitHub git source: %s" % (rctx.attr.crate, source))
    repository = source[len(prefix):].split("?")[0].split("#")[0]
    if repository.endswith(".git"):
        repository = repository[:-len(".git")]
    commit = source.split("#")[1]
    name = rctx.attr.path.split("/")[-1]
    rctx.download(
        url = "https://raw.githubusercontent.com/%s/%s/%s" % (repository, commit, rctx.attr.path),
        output = name,
    )
    rctx.file("BUILD.bazel", 'exports_files(["%s"])\n' % name)

crate_git_file = repository_rule(
    implementation = _crate_git_file_impl,
    attrs = {
        "cargo_lock": attr.label(mandatory = True, allow_single_file = True),
        "crate": attr.string(mandatory = True),
        "path": attr.string(mandatory = True, doc = "The file's path in the crate's repository."),
    },
)
