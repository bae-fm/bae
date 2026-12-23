"""The Debian sysroot that the Linux C toolchain compiles and links against.

It is assembled from pinned packages of Debian 13 (trixie, glibc 2.41), the
box's own release: the FFmpeg and libvips archives need glibc 2.38 and later.
Each package is a .deb from snapshot.debian.org, whose URL holds a date, so the
bytes under a URL never change. The packages
unpack over one another into one root, as dpkg would install them. The root
has the C library and its headers, the GCC 14 runtime and C++ library, ALSA's
library and headers, which cpal links, and the libraries that the GPUI app
(apps/bae-gpui) links on Linux: libxcb, which x11rb links, libxkbcommon and its
X11 part, which xkbcommon links, and fontconfig and FreeType, which GPUI's font
code links through pkg-config, with the libraries and pkg-config files that
those two name.
"""

# Package URL to its SHA-256, for amd64.
load(":gpui_display_packages.bzl", "GPUI_DISPLAY_BUILD", "GPUI_DISPLAY_PACKAGES")
load(":gpui_vulkan.bzl", "GPUI_VULKAN_BUILD", "GPUI_VULKAN_PACKAGES")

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
    # The GPUI app's window system libraries: libxcb with the two libraries it
    # loads, libxkbcommon, and libxkbcommon's X11 part with the libxcb part it
    # loads.
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcb/libxcb1_1.17.0-2+b1_amd64.deb": "5c222a72d11b866447da31693254f738430726e3e065a384e82687b2fd2f978b",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcb/libxcb1-dev_1.17.0-2+b1_amd64.deb": "669949f8d5dff76616630d839b9047b76af553c62c376458094bd759f8fdb903",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxau/libxau6_1.0.11-1_amd64.deb": "689a9f0e0ba3e2c65431f864871e303ee904de69dd28abfc462663fae030227f",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxdmcp/libxdmcp6_1.1.5-1_amd64.deb": "0740dc760916b2008b45417a42a8fd7dd5de370fb57d31373f15034cda8acf0b",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcb/libxcb-xkb1_1.17.0-2+b1_amd64.deb": "a46b8d860fbff32c8021dac6036d83859c24ad8700cd1b977cda116d37a2dd35",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon0_1.7.0-2_amd64.deb": "f75ee544f55acc6a271debfab3ea4ae0458afc89d81cfe1a71137e07d4895b86",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon-dev_1.7.0-2_amd64.deb": "b62327152ae59bec442c0d7ae893520a3a3a2381100c83332e4a3497157ce5ec",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon-x11-0_1.7.0-2_amd64.deb": "b5cff6287d0d90b66224edfb7208709c5d35511215d87d2836919e4f7d367653",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon-x11-dev_1.7.0-2_amd64.deb": "5f1941cc4fc828bf3c4ec332ead6ca075f1c22150eccf3e42760f0d96b7f6cba",
    # Fontconfig and FreeType, which the GPUI app's font loader links, and the
    # libraries and pkg-config files they require: expat, libpng, Brotli,
    # bzip2 and zlib's headers.
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/f/fontconfig/libfontconfig1_2.15.0-2.3_amd64.deb": "7ae91ec59857cc8e375eb2bdd371a4a69daea38f7787d06d474a847867d852b1",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/f/fontconfig/libfontconfig-dev_2.15.0-2.3_amd64.deb": "e7c533d87da316da3b127d136c0d1f0238a936c4b0797cb5ab67ebac3cf7151e",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/f/freetype/libfreetype6_2.13.3+dfsg-1+deb13u1_amd64.deb": "e4947f3291528f03d574f2b01d5c5fc45c58c47480f32888a5cdf0f231ab584e",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/f/freetype/libfreetype-dev_2.13.3+dfsg-1+deb13u1_amd64.deb": "f58107859d9fa44206e64cf35bdbd4febdec66a33e456ce2e5e3712f01b6c895",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/e/expat/libexpat1_2.9.0-1~deb13u1_amd64.deb": "feff874772cae904ae4d24e917b35664952bec4b4ae9100a4edda5a7fa746832",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/e/expat/libexpat1-dev_2.9.0-1~deb13u1_amd64.deb": "f1fb8aa3165e8c8f20d9e37e1d421fe17eaeb647fcf8fe3305acf3afb315c677",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/libp/libpng1.6/libpng16-16t64_1.6.48-1+deb13u6_amd64.deb": "0f8034d1c2547760430c81e8d87e5d6acd533a3493c80cf76dbecd0343b6773c",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/libp/libpng1.6/libpng-dev_1.6.48-1+deb13u6_amd64.deb": "c340b3a68d3e494290db3952293cbb64f01a8ea1ac75ae0ac6980a3418782415",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/b/brotli/libbrotli1_1.1.0-2+deb13u1_amd64.deb": "db46824c60fee46aff3cc0be3e5f736bc606cae669b1fb17516a41e8073251a9",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/b/brotli/libbrotli-dev_1.1.0-2+deb13u1_amd64.deb": "e2caf8700d5b786049bec7eeadf57dd2d8dc8523084f957e74e2e6dbba166fee",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/b/bzip2/libbz2-1.0_1.0.8-6_amd64.deb": "cba4cda04244b5e481bb15524bc3c983a7d1b6f330013b9b381706a2fcb65310",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/b/bzip2/libbz2-dev_1.0.8-6_amd64.deb": "b395471bf69087a18a6baa04d68a9d50497b20f8a2602d9729c7069f820bbe6b",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/z/zlib/zlib1g-dev_1.3.dfsg+really1.3.1-1+deb13u1_amd64.deb": "88ebb839a7a54c97dceb647e2a2bfa2451d6f440801ceef3d56f654022637eb9",
}

# The same packages for arm64, which the arm64 release of the GPUI app links with.
ARM64_PACKAGES = {
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/glibc/libc6_2.41-12+deb13u5_arm64.deb": "0966fc3da1a26cc57647c68b5736f791b6e7eb498173a7993f63b6c89b4ed4f5",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/glibc/libc6-dev_2.41-12+deb13u5_arm64.deb": "ff13ef61799ef4a9526a9e9568a8b91311f25f4211ea2ab1dd63028c000b0451",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/glibc/libc-dev-bin_2.41-12+deb13u5_arm64.deb": "44c20e31afd22ddbd40983c908377627b2f95c12b01f2989db8ead23f7f8aaeb",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/l/linux/linux-libc-dev_6.12.118-1_all.deb": "e3616a753c42c5591778df05c98a22db3b8731e7e8611aaeed4b89e14cb5271b",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt1_4.4.38-1_arm64.deb": "b9aaa808aa3812b3de3e54eb5dfb16762c1779db032604abef2354c02fdc29b8",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcrypt/libcrypt-dev_4.4.38-1_arm64.deb": "eec6d4658495cdb8ce505cad91e0918edb8086677f280f3851c07ccd70543054",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libgcc-s1_14.2.0-19_arm64.deb": "1108bc87879833d6d9a145f22a4a15cddb34e065b4b5f4b97bee586adbac2851",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libgcc-14-dev_14.2.0-19_arm64.deb": "64b8ebc7182a69aa9525df6eab5e7eb849b947e350d821549f8a8a3e9b19e5ba",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/gcc-14-base_14.2.0-19_arm64.deb": "34ee90679b018c0e64234747a4c4c0ae6b7f63541115037465a8627c2dfbc594",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libstdc++-14-dev_14.2.0-19_arm64.deb": "8760122d044cd8eb8c69426311d6b5ce7bb8f0f76e9cda1944d153ae878138f8",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/g/gcc-14/libstdc++6_14.2.0-19_arm64.deb": "6669b0c52a2e7c6af9adfdabce3ff6e286065cdfbc7b85280862b5f799daebee",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2t64_1.2.14-1+deb13u1_arm64.deb": "9c808d819ccddc37c793dd3186c2ecd858b2feb2474cebb883f70386e7890d39",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-dev_1.2.14-1+deb13u1_arm64.deb": "fd28b8f24feac0a6f1d3e3181ea097741d3f291f95c193bffa179a28dca3b612",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/a/alsa-lib/libasound2-data_1.2.14-1+deb13u1_all.deb": "04688afdff3769c0f685541daed7b2f6f0cb946799ddf1d5847ddf11fe245559",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/z/zlib/zlib1g_1.3.dfsg+really1.3.1-1+deb13u1_arm64.deb": "0e41b3d7ad8ad7fcd36dd4d61ca91a70018478fc4af652e044f4be770784ddff",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcb/libxcb1_1.17.0-2+b1_arm64.deb": "d0178198e80ed4cacdececabe2c112ec88c7a9258cc11a55b8e267ab14a90d82",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcb/libxcb1-dev_1.17.0-2+b1_arm64.deb": "0a9a765046310884153ccf124c9dde25766274d6ce3edb1cb908a156d9613488",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxau/libxau6_1.0.11-1_arm64.deb": "ac1061728670f4626adaa1288953a0e6fb801c9cae72ee1c3231e63e2609d23a",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxdmcp/libxdmcp6_1.1.5-1_arm64.deb": "e10bbb0802181992ecf091e9425171850eee16068729c109214ba4924f81fb52",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxcb/libxcb-xkb1_1.17.0-2+b1_arm64.deb": "739b023ad82b4c9ac2c6cc9e6cc8602a17a05f7f5387d45a5a60eafdc17bf0e5",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon0_1.7.0-2_arm64.deb": "866888d3cfeb32388dd88a2615c4f78ebf8dd7b272821a83494cba260d8fa7d1",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon-dev_1.7.0-2_arm64.deb": "12bb0dda37d0314d0a1f3f3ba88a0efbdd5a1ac1cb78c9feb42fce04aa7b7dec",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon-x11-0_1.7.0-2_arm64.deb": "414ec70596c8193b309279dc6d8a35f809ffe5047addc3587a6d52eb462bebc5",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libx/libxkbcommon/libxkbcommon-x11-dev_1.7.0-2_arm64.deb": "8d19ec667c787b9a0b61e9e51765b431a79e863a8a90cedfc6a3f3e9c7ef7a1a",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/f/fontconfig/libfontconfig1_2.15.0-2.3_arm64.deb": "872781cf62926b68c34a4302a3caae334ff8d4d83a2b2477f8fb454460aadc99",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/f/fontconfig/libfontconfig-dev_2.15.0-2.3_arm64.deb": "900c6ec77004811e24ca5e014f663e910802ee505c3c29dbd93a8c8325085af8",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/f/freetype/libfreetype6_2.13.3+dfsg-1+deb13u1_arm64.deb": "0c426e83f1af816b9a4df9056fd2238463d1cd07969ee640965da9fb6ecaf107",
    "https://snapshot.debian.org/archive/debian-security/20261201T000000Z/pool/updates/main/f/freetype/libfreetype-dev_2.13.3+dfsg-1+deb13u1_arm64.deb": "967117e243f1ac18cb822db246ff6c4f482fd272e89ea8b3b7760871ca74b3fe",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/e/expat/libexpat1_2.9.0-1~deb13u1_arm64.deb": "d9e1c50fcdad079fe16d77f1578adcc763be1bf7f2da7fa8adca7010b0c84c83",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/e/expat/libexpat1-dev_2.9.0-1~deb13u1_arm64.deb": "d8bc76e2628931aff14bebc69fcfdc1597e0f467db56a3cabb98ce544c6dea75",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libp/libpng1.6/libpng16-16t64_1.6.48-1+deb13u6_arm64.deb": "57177299a638e30032a7191cc32a1b25fe4de7565164d770685d6d7f56771317",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/libp/libpng1.6/libpng-dev_1.6.48-1+deb13u6_arm64.deb": "34f1d78e9ee56801083f843acc0e84cb331d751ddfa7ac834e0ac18ed46bdde9",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/b/brotli/libbrotli1_1.1.0-2+deb13u1_arm64.deb": "a8caceeddd3a407888234ef488e0a773299e05fac703c8695166a0a9bc86587f",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/b/brotli/libbrotli-dev_1.1.0-2+deb13u1_arm64.deb": "e9a8ff07a9101640e46fb1f1682ec2d2563edad85a2a212b10b80f3f832146c3",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/b/bzip2/libbz2-1.0_1.0.8-6_arm64.deb": "3537fe4fc577a60c8a9568873cd577db7ebc135eb8bb1825f18caf8972d9d2f2",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/b/bzip2/libbz2-dev_1.0.8-6_arm64.deb": "580ca6907c86073e275241fc25448bd7867938d0c326cc3975a9ea84f8a7ba0f",
    "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/z/zlib/zlib1g-dev_1.3.dfsg+really1.3.1-1+deb13u1_arm64.deb": "b8f6740af90accda9a571ae7f3e5b0a40a83c2e9d095f4cab56b92b8ae744757",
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
        urls = [url]
        if rctx.attr.mirror:
            urls.append(rctx.attr.mirror + "/pool/" + url.split("/pool/", 1)[1])
        rctx.download_and_extract(url = urls, sha256 = sha256, type = "deb", output = package)
        rctx.extract(package + "/data.tar.xz")
        rctx.delete(package)

    # Debian 13 installs every library under /usr, and base-files, which no
    # sysroot needs otherwise, links /lib and /lib64 to it. The C library's
    # linker scripts name /lib/x86_64-linux-gnu and /lib64, or on arm64
    # /lib/aarch64-linux-gnu and the loader in /lib, so those are linked. /lib itself is not: clang looks for GCC in the
    # sysroot's /lib before its /usr/lib, and from a GCC found in /lib/gcc it
    # takes the C++ headers from /include, which Debian has under /usr.
    for path in ("lib/x86_64-linux-gnu", "lib64", "lib/aarch64-linux-gnu", "lib/ld-linux-aarch64.so.1"):
        if rctx.path("usr/" + path).exists and not rctx.path(path).exists:
            rctx.symlink("usr/" + path, path)
    rctx.file("BUILD.bazel", rctx.attr.build_file_content)

_debian_sysroot = repository_rule(
    implementation = _debian_sysroot_impl,
    attrs = {
        "build_file_content": attr.string(default = SYSROOT_BUILD),
        "mirror": attr.string(),
        "packages": attr.string_dict(mandatory = True),
    },
)

def _debian_sysroots_impl(mctx):
    _debian_sysroot(name = "linux_x86_64_sysroot", packages = AMD64_PACKAGES)
    _debian_sysroot(name = "linux_aarch64_sysroot", packages = ARM64_PACKAGES)
    _debian_sysroot(
        name = "gpui_displays",
        packages = GPUI_DISPLAY_PACKAGES,
        mirror = "https://deb.debian.org/debian",
        build_file_content = GPUI_DISPLAY_BUILD,
    )
    _debian_sysroot(
        name = "gpui_vulkan",
        packages = GPUI_VULKAN_PACKAGES,
        mirror = "https://deb.debian.org/debian",
        build_file_content = GPUI_VULKAN_BUILD,
    )
    # The MinGW-w64 common package contains the headers. The architecture
    # packages add links to them and import libraries, which a check skips.
    _debian_sysroot(
        name = "mingw_headers",
        packages = {
            "https://snapshot.debian.org/archive/debian/20261201T000000Z/pool/main/m/mingw-w64/mingw-w64-common_12.0.0-5_all.deb": "97dce5d0d8aff1cade4786ad4ef5078345477a598829afcac2e7f2fbc5399990",
        },
    )
    return mctx.extension_metadata(reproducible = True)

debian_sysroots = module_extension(implementation = _debian_sysroots_impl)
