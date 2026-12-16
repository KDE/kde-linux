// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
// SPDX-FileCopyrightText: 2024 Harald Sitter <sitter@kde.org>
// SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

use std::{env, fs, path::PathBuf};

use crate::common::{Result, is_live, link_unit, write_unit};

pub fn run() -> Result {
    let normal_dir = PathBuf::from(env::args_os().nth(1).ok_or("no output directory given")?);

    if !is_live()? {
        return Ok(());
    }

    let Ok(partlabel) = fs::canonicalize("/dev/disk/by-partlabel/KDELinuxLive") else {
        return Ok(());
    };

    let Ok(gpt_root) = fs::canonicalize("/dev/gpt-auto-root") else {
        return Ok(());
    };

    if partlabel != gpt_root {
        return Ok(());
    }

    write_unit(
        &normal_dir,
        "var-lib-flatpak.mount",
        r"[Unit]
Description=Mount unit for /var/lib/flatpak
Before=kde-linux-volatile-var-lib-flatpak.service

[Mount]
What=/usr/share/factory/var/lib/flatpak
Where=/var/lib/flatpak
Options=bind

[Install]
WantedBy=multi-user.target
",
    )?;
    link_unit(
        &normal_dir,
        "multi-user.target.wants",
        "../var-lib-flatpak.mount",
    )?;

    write_unit(
        &normal_dir,
        "run-extensions-live.mount",
        r"[Unit]
Description=KDE Linux Live Session Sysext
Before=kde-linux-live-setup.service

[Mount]
What=/dev/disk/by-partlabel/KDELinuxLiveExt
Where=/run/extensions/live
Type=erofs
Options=ro
",
    )?;
    link_unit(
        &normal_dir,
        "multi-user.target.wants",
        "../run-extensions-live.mount",
    )?;

    // Pulled in here so it stays unreachable on installed systems
    let live_setup = "/usr/lib/systemd/system/kde-linux-live-setup.service";
    link_unit(&normal_dir, "multi-user.target.requires", live_setup)?;
    link_unit(&normal_dir, "display-manager.service.requires", live_setup)?;

    write_unit(
        &normal_dir,
        r"run-kde\x2dlinux\x2dincus.mount",
        r"[Unit]
Description=Temporary storage for Incus in the KDE Linux live session
Before=kde-linux-live-incus-storage.service

[Mount]
What=tmpfs
Where=/run/kde-linux-incus
Type=tmpfs
Options=mode=0700,size=50%
",
    )?;

    write_unit(
        &normal_dir,
        "kde-linux-live-incus-storage.service",
        r"[Unit]
Description=Prepare ephemeral Incus storage for the KDE Linux live session
DefaultDependencies=no
Requires=run-extensions-live.mount run-kde\x2dlinux\x2dincus.mount
After=local-fs.target run-extensions-live.mount run-kde\x2dlinux\x2dincus.mount
Before=sockets.target incus.service incus.socket incus-user.socket kapsule-daemon.service

[Service]
Type=oneshot
ExecStart=/run/extensions/live/usr/lib/kde-linux-live-incus-storage
RemainAfterExit=yes
",
    )?;
    link_unit(
        &normal_dir,
        "multi-user.target.requires",
        "../kde-linux-live-incus-storage.service",
    )?;

    Ok(())
}
