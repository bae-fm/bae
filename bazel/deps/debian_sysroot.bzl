"""The Debian sysroot that the Linux C toolchain compiles and links against.

It is assembled from pinned packages of Debian 12 (bookworm, glibc 2.36): the
FFmpeg and libvips archives need glibc 2.34 and later, which the box and its
newer Debian also provide. Each package is a .deb from snapshot.debian.org,
whose URL holds a date, so the bytes under a URL never change. The packages
unpack over one another into one root, as dpkg would install them. The root
has the C library and its headers, the GCC 12 runtime and C++ library, and
ALSA's library and headers, which cpal links.
"""

# Package URL to its SHA-256, for amd64.
AMD64_PACKAGES = {
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/g/glibc/libc6_2.36-9+deb12u7_amd64.deb": "eba944bd99c2f5142baf573e6294a70f00758083bc3c2dca4c9e445943a3f8e6",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/g/glibc/libc6-dev_2.36-9+deb12u7_amd64.deb": "26d7b128d9cdba9c30028d382aa265514616a6cdc08643f7397a32eba3a3bd60",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/g/glibc/libc-dev-bin_2.36-9+deb12u7_amd64.deb": "176dfc2e819d5b2b0c3626f6c08d79a30c39639001b3a464327a4683b95e3611",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/l/linux/linux-libc-dev_6.1.192-3_amd64.deb": "1b699a9cf27fd36f295b8f7615b73cea8d2d11d43c275c2aca1f4a7a7d14c4ea",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt1_4.4.33-2_amd64.deb": "f5f60a5cdfd4e4eaa9438ade5078a57741a7a78d659fcb0c701204f523e8bd29",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt-dev_4.4.33-2_amd64.deb": "81ccd29130f75a9e3adabc80e61921abff42f76761e1f792fa2d1bb69af7f52f",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libgcc-s1_12.2.0-14+deb12u1_amd64.deb": "3016e62cb4b7cd8038822870601f5ed131befe942774d0f745622cc77d8a88f7",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libgcc-12-dev_12.2.0-14+deb12u1_amd64.deb": "d720259380a84f2ffc6fe516eff5cbe9c8a005138e8d6a5748747ba4b3404a82",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/gcc-12-base_12.2.0-14+deb12u1_amd64.deb": "1896a2aacf4ad681ff5eacc24a5b0ca4d5d9c9b9c9e4b6de5197bc1e116ea619",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libstdc++-12-dev_12.2.0-14+deb12u1_amd64.deb": "d28def6c23630432b57cb38a4c2fd67a79d4e0484027386ca6e8d6005c3d7a73",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libstdc++6_12.2.0-14+deb12u1_amd64.deb": "5cd3171216d4ab0fc911cfe9c35509bf2dd8f47761c43b7f6a4296701551a24d",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2_1.2.8-1+b1_amd64.deb": "44c77b076a7b11ae99712439022d822245b1994c435da564ebd320bb676faf4c",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-dev_1.2.8-1+b1_amd64.deb": "6eddd5b43c03cdd769f6b6f4506abcbc84c19d4bada2b3036d1fd921a9875d7a",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-data_1.2.8-1_all.deb": "fe0780d2d3674b2977e0acb0d48b448ad72ba1642564b7dc537f55e839984c2d",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/z/zlib/zlib1g_1.2.13.dfsg-1+deb12u1_amd64.deb": "ad9f1ea0537a32c9eaecc619563a9db596a5dee33afce8393b1083f22d301e1d",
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
    rctx.file("BUILD.bazel", SYSROOT_BUILD)

_debian_sysroot = repository_rule(
    implementation = _debian_sysroot_impl,
    attrs = {"packages": attr.string_dict(mandatory = True)},
)

def _debian_sysroots_impl(mctx):
    _debian_sysroot(name = "linux_x86_64_sysroot", packages = AMD64_PACKAGES)
    return mctx.extension_metadata(reproducible = True)

debian_sysroots = module_extension(implementation = _debian_sysroots_impl)
