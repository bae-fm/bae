"""The Debian sysroot that the Linux C toolchain compiles and links against.

It is assembled from pinned packages of Debian 12 (bookworm, glibc 2.36): the
FFmpeg and libvips archives need glibc 2.34 and later, which the box and its
newer Debian also provide. Each package is a .deb from snapshot.debian.org,
whose URL holds a date, so the bytes under a URL never change. The packages
unpack over one another into one root, as dpkg would install them. The root
has the C library and its headers, the GCC 12 runtime and C++ library, and
ALSA's library and headers, which cpal links.
"""

# Package URL to its SHA-256, for arm64.
ARM64_PACKAGES = {
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/g/glibc/libc6_2.36-9+deb12u7_arm64.deb": "84f9a8f8fa182c17e998c6094293ff0f4d504bfdb9b856802cf28b5d272ed303",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/g/glibc/libc6-dev_2.36-9+deb12u7_arm64.deb": "20285d9082f7c0587f72cc79a98f75b60782d7edaa1550e8cfe5a337883fd78e",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/g/glibc/libc-dev-bin_2.36-9+deb12u7_arm64.deb": "4fc3636abaf7abf067fb0402c0d8fd34c60ae9761ac34bdee8bc932d49f4849b",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/l/linux/linux-libc-dev_6.1.192-3_arm64.deb": "c3ce0603f4bfce239f7e81bd528dd7180cda84aef98601455bcb52b5afe1f6d0",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt1_4.4.33-2_arm64.deb": "eea0ad76ea5eb507127fea0c291622ea4ecdbb71c4b9a8ed9c76ae33fc1a0127",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt-dev_4.4.33-2_arm64.deb": "8f40a050f6d54b47b0972f77ea29932573e0e6b4521b833c9d825f46a9db8b75",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libgcc-s1_12.2.0-14+deb12u1_arm64.deb": "576926b283613db80168ddf76380a3bd877602778cf0d226caa7bfbfa71eacf3",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libgcc-12-dev_12.2.0-14+deb12u1_arm64.deb": "c83d28b7c3397c25f15ae17783fce78716a3d7cd415940940cc2af8dc4db8d6d",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/gcc-12-base_12.2.0-14+deb12u1_arm64.deb": "674cf6cba6d432bd200c45fe866c1652c7a53523cc2e7a613e05bc4abf7b5440",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libstdc++-12-dev_12.2.0-14+deb12u1_arm64.deb": "b74b18927037498c10c8c5dd7a0abe132b4d90188ca5d6e899a4f777c6d52a74",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-12/libstdc++6_12.2.0-14+deb12u1_arm64.deb": "26e138c677a985775331373828a6c286c551ff397cb735d00e2383cb273d1cb2",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2_1.2.8-1+b1_arm64.deb": "9fa889400fcee4b92c8f4a2fafbb7f2cd33444d9ec1665a71002ab67c06114bb",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-dev_1.2.8-1+b1_arm64.deb": "263668e5ce831d3a8426bd342beba7e94925e893a4a5a285252b8f3ed6b3f5ee",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-data_1.2.8-1_all.deb": "fe0780d2d3674b2977e0acb0d48b448ad72ba1642564b7dc537f55e839984c2d",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/z/zlib/zlib1g_1.2.13.dfsg-1+deb12u1_arm64.deb": "61477d8059daf1765683a73099cc17941e1970acb520fd238646dedf99eb16f6",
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
    _debian_sysroot(name = "linux_arm64_sysroot", packages = ARM64_PACKAGES)
    return mctx.extension_metadata(reproducible = True)

debian_sysroots = module_extension(implementation = _debian_sysroots_impl)
