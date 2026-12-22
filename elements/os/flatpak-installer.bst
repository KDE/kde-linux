# SPDX-FileCopyrightText: 2026 Philip Grant <pg_kde_invent@runbox.com>
# SPDX-License-Identifier: BSD-2-Clause

kind: pyproject

build-depends:
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:public-stacks/buildsystem-python-setuptools.bst

depends:
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:components/python3.bst
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:components/pygobject.bst
- kde-linux-packages.bst:kde-buildstream.bst:freedesktop-sdk.bst:components/python3-pyyaml.bst

sources:
- kind: git_repo
  url: invent:system/flatpak-installer-tooling
  track: master
  ref: 862e7cae6e32d476edd9b0ac1e88d96cf61a91cd
