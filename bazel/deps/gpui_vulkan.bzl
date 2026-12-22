"""Pinned Debian Vulkan runtime for headless GPUI shots."""

DEBIAN_GPUI_SNAPSHOT = "https://snapshot.debian.org/archive/debian/20261221T000000Z/"

GPUI_VULKAN_PACKAGES = {
    DEBIAN_GPUI_SNAPSHOT + "pool/main/v/vulkan-loader/libvulkan1_1.4.309.0-1_amd64.deb": "f47da79cd140264fe21cceb08bc87a71bc7fec05819e4a421f3f518d21101a37",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/m/mesa/mesa-vulkan-drivers_25.0.7-2+deb13u1_amd64.deb": "caf2f7d296b7522efe74e40a74bce762a3ce84c33b53b5e54e1248ac2e0a13a5",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libd/libdrm/libdrm2_2.4.124-2_amd64.deb": "fe2276901c7cd7b8079de63072d37fe1cbeb4eb001a3bc1f1d662ad89aa0890e",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/e/elfutils/libelf1t64_0.192-4_amd64.deb": "94497b7e17b6f574a0605b380d454e20d3f01a9c63b70c2a2263f679d30053e1",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/e/expat/libexpat1_2.9.0-1~deb13u1_amd64.deb": "feff874772cae904ae4d24e917b35664952bec4b4ae9100a4edda5a7fa746832",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/l/llvm-toolchain-19/libllvm19_19.1.7-3+b1_amd64.deb": "db0d614d61345ca710fb73e75105f1ec6e38898fa7b3aa99fa7eb7d8b0a11d57",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libe/libedit/libedit2_3.1-20250104-1_amd64.deb": "b002ea172b9c1e34a67bc497c523c67bb74c3f0a4e98113cb083990a1f1d3bfe",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libb/libbsd/libbsd0_0.12.2-2_amd64.deb": "e5a85986fa6bec3307ab1bc860736b478b331882bc45e17675a7bdf88eecb43a",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libm/libmd/libmd0_1.1.0-2+b1_amd64.deb": "7244ec3839b61fac0c1884fe08aaa040f26e8f1f35f1f5d3482eacefd30d1b44",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/n/ncurses/libtinfo6_6.5+20250216-2_amd64.deb": "8b9f6a7983e9418564e48a627518de4c03917b56efe68d7f3e93bd8fffa1cc10",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libf/libffi/libffi8_3.4.8-2_amd64.deb": "0ebdc340de33333639c3c63874cd4b15ac2e83dfa1ef3053b7eefaf4919f4f68",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxml2/libxml2_2.12.7+dfsg+really2.9.14-2.1+deb13u3_amd64.deb": "e0c6b63ce4602a036a526f60fe5e6c1586710688058d98fc1001b9b3147b7efd",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/x/xz-utils/liblzma5_5.8.1-1+deb13u2_amd64.deb": "b38acab30f295bf1066a6632e31cbd0a1980f2924b38040cda131d5dea5384ec",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/z/z3/libz3-4_4.13.3-1_amd64.deb": "71383373523ef62d47eccf660cf6535c3febcbb3f88e54cb7a43124014b57359",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/w/wayland/libwayland-client0_1.23.1-3_amd64.deb": "d1607e1db1a7c5378a2e5c6ae7b20f64dc6acf134f953d84a7f5204b74339f33",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libx11/libx11-xcb1_1.8.12-1_amd64.deb": "e05f94d21a932fba5b09b9b13d99df776b155d3bc792c0e294451df9ffe1ba25",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb-dri3-0_1.17.0-2+b1_amd64.deb": "f446d42fb5fcebbb3e347368ba83616769fdb271d85b2f49048e337f3163d267",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb-present0_1.17.0-2+b1_amd64.deb": "db95ea4630c55bd7f3281cb60ccf75b1627ef2f4399e1939f8f6161e584a92fb",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb-randr0_1.17.0-2+b1_amd64.deb": "f5d9fe5fdf797918f81f0abf6cfd4270bd54659540cddb4da709ab7154523214",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb-shm0_1.17.0-2+b1_amd64.deb": "d1777a813f484e89f3dcaadd1d5f2b1a13e9313b6bf70eded16d8ce743208fef",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb-sync1_1.17.0-2+b1_amd64.deb": "0ce4770ed1505be9ddc6473045e4662d062aff2f3077ee684265f01cfb543559",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb-xfixes0_1.17.0-2+b1_amd64.deb": "f9c1aafc18bf9e4662e34bbaf3bb00f1f4e8c2fc1dd786fdfb6cb9cb6c64fae7",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxshmfence/libxshmfence1_1.3.3-1_amd64.deb": "7b339e9e5b2349723d35af4df89bcc7aa456bbdf8ba1754358f9b44c3fe1f964",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libx11/libx11-6_1.8.12-1_amd64.deb": "b5a3fd3bf8c8fd0364bfb9bea00dcba7fc301229bd02dded084632d31f5b0fb3",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb1_1.17.0-2+b1_amd64.deb": "5c222a72d11b866447da31693254f738430726e3e065a384e82687b2fd2f978b",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxau/libxau6_1.0.11-1_amd64.deb": "689a9f0e0ba3e2c65431f864871e303ee904de69dd28abfc462663fae030227f",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxdmcp/libxdmcp6_1.1.5-1_amd64.deb": "0740dc760916b2008b45417a42a8fd7dd5de370fb57d31373f15034cda8acf0b",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libz/libzstd/libzstd1_1.5.7+dfsg-1_amd64.deb": "2f6a2aeacfc925eba8b00ac9139bc4bfccf8cacb09eb93de067074b26948eef9",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxkbcommon/libxkbcommon0_1.7.0-2_amd64.deb": "f75ee544f55acc6a271debfab3ea4ae0458afc89d81cfe1a71137e07d4895b86",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxkbcommon/libxkbcommon-x11-0_1.7.0-2_amd64.deb": "b5cff6287d0d90b66224edfb7208709c5d35511215d87d2836919e4f7d367653",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libx/libxcb/libxcb-xkb1_1.17.0-2+b1_amd64.deb": "a46b8d860fbff32c8021dac6036d83859c24ad8700cd1b977cda116d37a2dd35",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/f/fontconfig/libfontconfig1_2.15.0-2.3_amd64.deb": "7ae91ec59857cc8e375eb2bdd371a4a69daea38f7787d06d474a847867d852b1",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/f/freetype/libfreetype6_2.13.3+dfsg-1+deb13u2_amd64.deb": "b57a449c874f2cc126a48149daa27b8d1a8935fbf1609ccfe28ca1610d00ee29",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/libp/libpng1.6/libpng16-16t64_1.6.48-1+deb13u6_amd64.deb": "0f8034d1c2547760430c81e8d87e5d6acd533a3493c80cf76dbecd0343b6773c",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/b/brotli/libbrotli1_1.1.0-2+deb13u1_amd64.deb": "db46824c60fee46aff3cc0be3e5f736bc606cae669b1fb17516a41e8073251a9",
    DEBIAN_GPUI_SNAPSHOT + "pool/main/b/bzip2/libbz2-1.0_1.0.8-6_amd64.deb": "cba4cda04244b5e481bb15524bc3c983a7d1b6f330013b9b381706a2fcb65310",
}

GPUI_VULKAN_BUILD = """
filegroup(
    name = "runtime",
    srcs = glob(["usr/lib/x86_64-linux-gnu/*.so*"]) + [":lavapipe_manifest"],
    visibility = ["//visibility:public"],
)

exports_files(["usr/share/vulkan/icd.d/lvp_icd.json"])

alias(
    name = "lavapipe_manifest",
    actual = "usr/share/vulkan/icd.d/lvp_icd.json",
    visibility = ["//visibility:public"],
)
"""
