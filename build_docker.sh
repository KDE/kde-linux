#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
# SPDX-FileCopyrightText: 2024 Harald Sitter <sitter@kde.org>
# SPDX-FileCopyrightText: 2024 Bruno Pajdek <brupaj@proton.me>

# Builds KDE Linux inside of an Arch Linux Docker or Podman container.

# Exit immediately if any command fails.
set -e

# Store the absolute path the script is located in to $SCRIPT_DIR.
SCRIPT_DIR="$(readlink --canonicalize "$(dirname "$0")")"

CONTAINER_RUNTIME="docker"
MIRRORS_COUNTRY=""
PARALLEL_DOWNLOADS=""

while [ $# -gt 0 ]; do
  case "$1" in
    --podman)
      CONTAINER_RUNTIME="podman"
      shift
      ;;
    --country)
      MIRRORS_COUNTRY="$2"
      shift 2
      ;;
    --parallel)
      PARALLEL_DOWNLOADS="$2"
      shift 2
      ;;
    --help)  # New help option
      echo "Usage: $0 [options]"
      echo "Options:"
      echo "  --podman                Use podman instead of docker"
      echo "  --country <country code> Set the country code for mirrors"
      echo "  --parallel <number>     Set the number of parallel downloads"
      echo "  --help                  Display this help message"
      exit 0
      ;;
    *)
      echo "Unknown option: $1"
      exit 1
      ;;
  esac
done

# Print all commands before they are executed.
set -x

ENGINE_OPTIONS=""
if [ "$CONTAINER_RUNTIME" = "podman" ]; then
  # Rootless podman by default logs stdout and stderr to the journal - suppress this
  ENGINE_OPTIONS="$ENGINE_OPTIONS --log-driver=none"

  # podman requires the volume mount points to exist already
  mkdir -p "${SCRIPT_DIR}/kde-linux.cache/pacman"
  mkdir -p "${SCRIPT_DIR}/kde-linux.cache/mkosi.pacman"
  mkdir -p "${SCRIPT_DIR}/kde-linux.cache/flatpak"
fi

# Exit if Docker or Podman are not available.
if ! command -v "$CONTAINER_RUNTIME" > /dev/null 2>&1; then
  echo "$CONTAINER_RUNTIME not available on the system! Make sure it is installed."
  exit 1
fi

# Make sure we have the latest available Arch Linux image.
$CONTAINER_RUNTIME pull archlinux:latest

ENV_OPTIONS=""
if [ -n "$MIRRORS_COUNTRY" ];
then
  ENV_OPTIONS="$ENV_OPTIONS -e MIRRORS_COUNTRY=$MIRRORS_COUNTRY"
fi

if [ -n "$PARALLEL_DOWNLOADS" ];
then
  ENV_OPTIONS="$ENV_OPTIONS -e PARALLEL_DOWNLOADS=$PARALLEL_DOWNLOADS"
fi

# shellcheck disable=SC2086
# Spin up a new Arch Linux container and run the in_docker.sh script inside of it,
# passing any command line arguments to it and mounting $SCRIPT_DIR to /workspace.
$CONTAINER_RUNTIME run \
  --privileged \
  --volume="${SCRIPT_DIR}:/workspace" \
  --volume="${SCRIPT_DIR}/kde-linux.cache/pacman:/var/cache/pacman/pkg" \
  --volume="${SCRIPT_DIR}/kde-linux.cache/mkosi.pacman:/var/cache/mkosi.pacman" \
  --volume="${SCRIPT_DIR}/kde-linux.cache/flatpak:/var/lib/flatpak" \
  --volume="/dev:/dev" \
  --workdir="/workspace" \
  --rm \
  $ENGINE_OPTIONS \
  $ENV_OPTIONS \
  archlinux:latest \
  /workspace/in_docker.sh "$@"
