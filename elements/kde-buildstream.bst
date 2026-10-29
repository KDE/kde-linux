# SPDX-FileCopyrightText: 2026 KDE Linux Contributors
# SPDX-License-Identifier: BSD-2-Clause

kind: junction

sources:
- kind: git_repo
  url: invent:packaging/kde-buildstream.git
  track: work/apol/gen-kde
  ref: 7b08c49da64594a9568efc45c57467d0dfa87db9

config:
  overrides:
    plugins/buildstream-plugins-community.bst: plugins/buildstream-plugins-community.bst
