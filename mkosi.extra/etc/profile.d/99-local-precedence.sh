# SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
# SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>
# shellcheck shell=sh

# Setup PATH to let ~/.local and after that /opt/local mask everything
export PATH="$HOME/.local/bin:$HOME/.local/sbin:/opt/local/sbin:/opt/local/bin:$PATH"

# For .desktop files and systemd
export XDG_DATA_DIRS="$HOME/.local/share:/opt/local/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
# XDG_CONFIG_HOME is already searched before these directories.
export XDG_CONFIG_DIRS="/opt/local/etc/xdg:${XDG_CONFIG_DIRS:-/etc/xdg}"

# pkgconfig
export PKG_CONFIG_PATH="$HOME/.local/lib/pkgconfig:/opt/local/lib/pkgconfig:/opt/local/share/pkgconfig:${PKG_CONFIG_PATH:-}"
