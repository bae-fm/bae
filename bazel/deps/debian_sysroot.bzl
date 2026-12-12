"""The Debian sysroot that the Linux C toolchain compiles and links against.

It is assembled from pinned packages of Debian 13 (trixie, glibc 2.41), the
box's own release: the FFmpeg and libvips archives need glibc 2.38 and later.
Each package is a .deb from snapshot.debian.org, whose URL holds a date, so the
bytes under a URL never change. The packages
unpack over one another into one root, as dpkg would install them. The root
has the C library and its headers, the GCC 14 runtime and C++ library, and
ALSA's library and headers, which cpal links.
"""

# Package URL to its SHA-256, for amd64.
AMD64_PACKAGES = {
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/glibc/libc6_2.41-12+deb13u5_amd64.deb": "b59b0625cd1a791375d40dab23a4d5d3d0641e3d0a773501becdc3725b7f99cf",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/glibc/libc6-dev_2.41-12+deb13u5_amd64.deb": "858f4d477cc39324f3c6582cdebcf38928fb385bb17b40518c77a7dccd296428",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/glibc/libc-dev-bin_2.41-12+deb13u5_amd64.deb": "9546268f031bd598f32262ea3ca8f2558cd41dcaada13dd1af9ad329c3dbf30c",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/l/linux/linux-libc-dev_6.12.118-1_all.deb": "e3616a753c42c5591778df05c98a22db3b8731e7e8611aaeed4b89e14cb5271b",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt1_4.4.38-1_amd64.deb": "0ebc144d662e3197982d1bf3a7b8b35ca845e54c68811de0328b1f0d7c67585c",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt-dev_4.4.38-1_amd64.deb": "98e2333aea8d64ca68f9b75c16256d3a05492fd8f9e6dba96adbc6f19e4f5a09",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libgcc-s1_14.2.0-19_amd64.deb": "3c71917b490d1a17aed43196a2787a256ecf060526cdb20216a74bedc061b150",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libgcc-14-dev_14.2.0-19_amd64.deb": "ca6f2d36d96b19b3eb71405b0b80134d8c89380b02204a2512e5c58ceb090628",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/gcc-14-base_14.2.0-19_amd64.deb": "5b6825de4263824b78c4c51f6476414f3b4e89c2ab63e81dc8b9b5501e867cf6",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libstdc++-14-dev_14.2.0-19_amd64.deb": "4b962fac5f1af0bd8b1b3f97e0f47b9d8e9a79e88802143f00ebfbd78ad87a7b",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libstdc++6_14.2.0-19_amd64.deb": "ab1fa05837aa7a92aae748fd07a18a35f7d18bb4a71c4724fe2bbf0e32089de0",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2t64_1.2.14-1+deb13u1_amd64.deb": "5495496142d57e5ad6d581ac5456ec3c87f872c109a2bfb815d154b673eebc67",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-dev_1.2.14-1+deb13u1_amd64.deb": "dfa8e8a133ef8704093d03464d86a3e86d26232baf1e3827aa030cb68c437e1c",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-data_1.2.14-1+deb13u1_all.deb": "04688afdff3769c0f685541daed7b2f6f0cb946799ddf1d5847ddf11fe245559",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/z/zlib/zlib1g_1.3.dfsg+really1.3.1-1+deb13u1_amd64.deb": "8c27c342230503b73dfde629642c3b352e87b554e06d60cf58772f236a305ceb",
}

SYSROOT_BUILD = """filegroup(
    name = "sysroot",
    srcs = glob(["*/**"]),
    visibility = ["//visibility:public"],
)
"""

def _debian_sysroot_impl(rctx):
    # Bazel unpacks a .deb into its control and data archives, which two
    # packages would overwrite in one folder, so each unpacks on its own.
    for index, (url, sha256) in enumerate(rctx.attr.packages.items()):
        package = "package-%d" % index
        rctx.download_and_extract(url = url, sha256 = sha256, type = "deb", output = package)
        rctx.extract(package + "/data.tar.xz")
        rctx.delete(package)

    # Debian 13 installs every library under /usr, and base-files, which no
    # sysroot needs otherwise, links /lib and /lib64 to it. The C library's
    # linker scripts name /lib/x86_64-linux-gnu and /lib64, so those two
    # folders are linked. /lib itself is not: clang looks for GCC in the
    # sysroot's /lib before its /usr/lib, and from a GCC found in /lib/gcc it
    # takes the C++ headers from /include, which Debian has under /usr.
    for folder in ("lib/x86_64-linux-gnu", "lib64"):
        if rctx.path("usr/" + folder).exists and not rctx.path(folder).exists:
            rctx.symlink("usr/" + folder, folder)
    rctx.file("BUILD.bazel", SYSROOT_BUILD)

_debian_sysroot = repository_rule(
    implementation = _debian_sysroot_impl,
    attrs = {"packages": attr.string_dict(mandatory = True)},
)

def _debian_sysroots_impl(mctx):
    _debian_sysroot(name = "linux_x86_64_sysroot", packages = AMD64_PACKAGES)
    return mctx.extension_metadata(reproducible = True)

debian_sysroots = module_extension(implementation = _debian_sysroots_impl)
