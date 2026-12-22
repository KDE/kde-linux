# SPDX-FileCopyrightText: 2025 Aleix Pol Gonzalez <aleix.pol@codethink.co.uk>
# SPDX-License-Identifier: BSD-2-Clause

kind: compose

build-depends:
- os/btrfs-migrator.bst
- os/run0-sudo-shim.bst
- os/etc-mstack.bst
- os/kde-linux-sysupdated.bst
- os/flatpak-installer.bst
- kde-linux-packages.bst:kde-buildstream.bst:os/deps.bst
- os/initial-scripts.bst
- os/os-release.bst
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- kde-linux-packages.bst:components/debian.bst

config:
  exclude:
  - debug
  - doc
  - tests
  - shells
  - static-blocklist
  include-orphans: True
