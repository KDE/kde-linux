# SPDX-License-Identifier: BSD-2-Clause
# SPDX-FileCopyrightText: 2026 Aleix Pol <aleixpol@kde.org>
# SPDX-FileCopyrightText: 2026 Harald Sitter <sitter@kde.org>

kind: manual

build-depends:
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:bootstrap/stripper.bst
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:components/binutils.bst # for objdump

depends:
- os/initrd-payload.bst
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:components/btrfs-progs.bst # runtime dep of btrfs stuff

config:
  install-commands:
  - |
    install -d "%{install-root}/etc/plymouth"
    install -d "%{install-root}/usr/share/plymouth/themes"
    cp -a mkosi-extra-src/usr/share/plymouth/plymouthd.defaults "%{install-root}/etc/plymouth/plymouthd.conf"
    cp -a mkosi-extra-src/usr/share/plymouth/themes/breeze-bgrt "%{install-root}/usr/share/plymouth/themes/breeze-bgrt"

sources:
- kind: local
  path: mkosi.extra
  directory: mkosi-extra-src
