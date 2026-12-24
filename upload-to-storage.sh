#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
# SPDX-FileCopyrightText: 2025-2026 Harald Sitter <sitter@kde.org>
# SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

set -eu

if [[ -z "${1:-}" ]]; then
    echo "Choice between --staging and --testing must be provided as argument." >&2
    exit 1
fi

STAGING=
TESTING=
while [[ $# -gt 0 ]]; do
    case "$1" in
        --staging)
            STAGING=1
            shift
            ;;
        --testing)
            TESTING=1
            shift
            ;;
        *)
            echo "Unknown option $1."
            exit 1
            ;;
    esac
done

if [[ "$STAGING" -eq 1 && "$TESTING" -eq 1 ]] || [[ "$STAGING" -ne 1 && "$TESTING" -ne 1 ]]; then
    echo "Must choose exactly one of --staging or --testing."
    exit 1
fi

# Output Directory
OUTDIR="${OUTDIR:-mkosi.output}"

. .kde-linux-metadata

# We need to wire up an ephemeral image-signing key pair for OpenQA. We can't use the production key, but we still need
# to test if the image can be upgraded to. Hence, create a key pair and pass it into OpenQA, where it will be injected
# into the system.
GNUPGHOME="$PWD/.openqa-gpg"
rm -rf "$GNUPGHOME"
mkdir -p "$GNUPGHOME"
chmod 700 "$GNUPGHOME"
gpg --batch --pinentry-mode loopback --homedir="$GNUPGHOME" --passphrase "" --quick-generate-key "KDE Linux openQA <linux@kde.org>" ed25519 sign 3d
SYSUPDATE_PUBKEY_B64=$(gpg --homedir="$GNUPGHOME" --export --armor "KDE Linux openQA <linux@kde.org>" | base64 -w0)

mv upload-tree upload-tree-old || true
if [ ! -d upload-tree ]; then
    mkdir -p upload-tree/sysupdate/v3/
    mkdir -p upload-tree/images/
    mv "$OUTDIR"/*.iso upload-tree/images/
    mv "$OUTDIR"/*.efi "$OUTDIR"/*.tar.zst "$OUTDIR"/*.erofs "$OUTDIR"/*.caibx upload-tree/sysupdate/v3/
    (
        cd upload-tree/images
        sha256sum -- *.iso > SHA256SUMS

        gpg --homedir="$GNUPGHOME" --output SHA256SUMS.gpg --detach-sign SHA256SUMS
    )
    (
        cd upload-tree/sysupdate/v3
        # shellcheck disable=SC2129
        sha256sum -- *.efi >> SHA256SUMS
        sha256sum -- *.tar.zst >> SHA256SUMS
        sha256sum -- *.erofs >> SHA256SUMS
        # Don't put .erofs.caibx into SHA256SUMS, it will break file matching.
        # https://github.com/systemd/systemd/issues/38605
        sha256sum -- *-x86-64.caibx >> SHA256SUMS

        # Sign, so test images can actually verify and upgrade from artifacts.
        gpg --homedir="$GNUPGHOME" --output SHA256SUMS.gpg --detach-sign SHA256SUMS
    )
fi

S3_TARGET=""

if [[ "${STAGING}" -eq 1 ]]; then
    S3_TARGET="s3+https://s3.kde.org/ci-build-artifacts/${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/p/$CI_PIPELINE_ID"
fi

if [[ "${TESTING}" -eq 1 ]]; then
    S3_TARGET="s3+https://s3.kde.org/ci-build-artifacts/${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/j/$CI_JOB_ID"
fi

go -C ./token-redeemer/ run .
go -C ./uploader/ run . --remote "$S3_TARGET"

# Point OpenQA at the image we just uploaded.
ISO_FILE=$(find upload-tree -maxdepth 1 -name '*.iso' | head -1 | xargs -r basename)
if [[ "${TESTING}" -eq 1 ]]; then
    echo "IMAGE_URL=https://ci-build-artifacts.s3.kde.org/${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/j/$CI_JOB_ID/$ISO_FILE" >> build.env
    echo "STAGING_CHANNEL_URL=https://ci-build-artifacts.s3.kde.org/${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/j/$CI_JOB_ID/sysupdate/v3/" >> build.env
fi
if [[ "${STAGING}" -eq 1 ]]; then
    echo "IMAGE_URL=https://ci-build-artifacts.s3.kde.org/${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/p/$CI_PIPELINE_ID/$ISO_FILE" >> build.env
    echo "STAGING_CHANNEL_URL=https://ci-build-artifacts.s3.kde.org/${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/p/$CI_PIPELINE_ID/sysupdate/v3/" >> build.env
fi

echo "VARIANT=${KDE_LINUX_EDITION}" >> build.env
echo "CHANNEL_URL=https://kde-linux-images.s3.kde.org/${KDE_LINUX_EDITION}/" >> build.env # For upgrade test flows

echo "SYSUPDATE_PUBKEY_B64=$SYSUPDATE_PUBKEY_B64" >> build.env
echo "UPSTREAM_CI_PIPELINE_URL=$CI_PIPELINE_URL" >> build.env

echo "𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏"
echo "You can find the raw disk images and sysupdate tree at:"
if [[ "${STAGING}" -eq 1 ]]; then
    echo "https://ci-build-artifacts.s3.kde.org/index.html#${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/j/$CI_JOB_ID/"
else
    echo "https://ci-build-artifacts.s3.kde.org/index.html#${CI_MERGE_REQUEST_SOURCE_PROJECT_PATH:-${CI_PROJECT_PATH}}/p/$CI_PIPELINE_ID/"
fi
echo "𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏𓃀𓂝𓏏"
