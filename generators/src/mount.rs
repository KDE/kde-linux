// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
// SPDX-FileCopyrightText: 2024-2026 Harald Sitter <sitter@kde.org>
// SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

use std::{
    env, fs, io,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

use crate::common::{Result, is_live, link_unit, log, os_release, partitions, write_unit};

const LOADER_VAR: &str =
    "/sys/firmware/efi/efivars/LoaderDevicePartUUID-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";
const XBOOTLDR: &str = "bc13c2ff-59e6-4262-a352-b275fd6f7172";

pub fn run() -> Result {
    let normal_dir = PathBuf::from(env::args_os().nth(1).ok_or("no normal directory given")?);
    let late_dir = PathBuf::from(env::args_os().nth(3).ok_or("no late directory given")?);

    if is_live()? {
        log("kde-linux.live=1 in cmdline. Not generating mount units.");
        return Ok(());
    }

    let os_release = os_release()?;
    let image_version = os_release.image_version().ok_or("no IMAGE_VERSION")?;

    if env::var("SYSTEMD_IN_INITRD").as_deref() == Ok("1") {
        generate_initrd(&normal_dir, &late_dir, image_version)?;
    } else {
        generate_debug_extension(&normal_dir, image_version)?;
        generate_boot(&normal_dir)?;
    }
    Ok(())
}

fn generate_initrd(normal_dir: &Path, late_dir: &Path, image_version: &str) -> io::Result<()> {
    write_unit(
        late_dir,
        "kde-linux-rootfs-transition.service",
        r"[Unit]
Description=Root Partition Transition
DefaultDependencies=no
Before=initrd-root-fs.target
Requires=systemd-fsck-root.service
After=systemd-fsck-root.service
Before=sysroot.mount
After=blockdev@dev-gpt\x2dauto\x2droot.target
# Let vconsole-setup do its setup before starting user interaction:
After=systemd-vconsole-setup.service

[Service]
ExecStart=/usr/lib/rootfs-transition
Type=oneshot
StandardOutput=tty
StandardInput=tty
StandardError=tty
RemainAfterExit=yes
",
    )?;
    link_unit(
        late_dir,
        "sysroot.mount.requires",
        "../kde-linux-rootfs-transition.service",
    )?;

    write_unit(
        late_dir,
        "sysroot-system.mount",
        r"[Unit]
Description=System Volume
Before=initrd-fs.target
After=sysroot.mount
After=blockdev@dev-gpt\x2dauto\x2droot.target

[Mount]
What=/dev/gpt-auto-root
Where=/sysroot/system
Options=rw,nodev,suid,exec,subvol=/,compress=zstd:-4
DirectoryMode=0700
",
    )?;
    link_unit(late_dir, "sysroot.mount.wants", "../sysroot-system.mount")?;

    write_unit(
        normal_dir,
        "sysusr-usr.mount",
        &format!(
            r"
[Unit]
Before=initrd-usr-fs.target
After=imports.target
After=blockdev@dev-gpt\x2dauto\x2droot.target

[Mount]
What=/sysroot/system/kde-linux_{image_version}.erofs
Where=/sysusr/usr
Options=ro,X-mount.subdir=usr
"
        ),
    )?;
    link_unit(
        normal_dir,
        "initrd-usr-fs.target.requires",
        "../sysusr-usr.mount",
    )?;

    // Bound from /sysusr and /sysetc, like systemd's own generators do
    write_unit(
        normal_dir,
        "sysroot-usr.mount",
        r"
[Unit]
Before=initrd-usr-fs.target

[Mount]
What=/sysusr/usr
Where=/sysroot/usr
Options=bind
",
    )?;
    link_unit(
        normal_dir,
        "initrd-fs.target.requires",
        "../sysroot-usr.mount",
    )?;

    write_unit(
        normal_dir,
        "sysetc-etc.mount",
        r"
[Unit]
Requires=kde-linux-etc-mstack.service
After=kde-linux-etc-mstack.service
After=sysroot-system.mount
After=sysroot-usr.mount
Before=initrd-fs.target

[Mount]
Type=overlay
What=overlay
Where=/sysetc/etc
# These are the same mount options as mstack would use, with index=off added.
Options=rw,relatime,lowerdir+=/sysroot/system/etc.mstack.v/etc_%A.mstack/layer@0,upperdir=/sysroot/system/etc.mstack.v/etc_%A.mstack/rw/data,workdir=/sysroot/system/etc.mstack.v/etc_%A.mstack/rw/work,redirect_dir=nofollow,uuid=on,metacopy=off,userxattr,index=off
",
    )?;
    link_unit(
        normal_dir,
        "initrd-fs.target.requires",
        "../sysetc-etc.mount",
    )?;

    write_unit(
        normal_dir,
        "sysroot-etc.mount",
        r"
[Unit]
Before=initrd-fs.target
Before=initrd-parse-etc.service

[Mount]
What=/sysetc/etc
Where=/sysroot/etc
Options=bind
",
    )?;
    link_unit(
        normal_dir,
        "initrd-fs.target.requires",
        "../sysroot-etc.mount",
    )
}

fn generate_debug_extension(normal_dir: &Path, image_version: &str) -> io::Result<()> {
    write_unit(
        normal_dir,
        "var-lib-extensions-debug.mount",
        &format!(
            r"[Unit]
Description=Mount unit for /var/lib/extensions/debug
ConditionPathExists=/system/@kde-linux_debug_{image_version}
Before=systemd-sysext.service
After=var.mount

[Mount]
What=/system/@kde-linux_debug_{image_version}
Where=/var/lib/extensions/debug
Type=none
Options=bind,nodev,x-gdu.hide,x-gvfs-hide

[Install]
WantedBy=systemd-sysext.service
"
        ),
    )?;
    link_unit(
        normal_dir,
        "systemd-sysext.service.wants",
        "../var-lib-extensions-debug.mount",
    )
}

/// Leaves /boot to gpt-auto if there is an XBOOTLDR the firmware can read, i.e. with the same file
/// system as the ESP. Otherwise mounts the ESP we booted from there. Our units win over gpt-auto's.
fn generate_boot(normal_dir: &Path) -> Result {
    let Some(esp_uuid) = booted_esp_uuid() else {
        return Ok(());
    };
    let Some(esp) = partitions(Path::new("/sys/class/block")).find(|p| p.uuid() == esp_uuid) else {
        return Ok(());
    };
    let esp_fs = esp.file_system();

    // .../block/sda/sda1 -> .../block/sda
    let disk = fs::canonicalize(&esp.sysfs)?.join("..");
    let xbootldr = partitions(&disk).find(|p| p.type_uuid() == XBOOTLDR && !p.no_auto());

    if esp_fs.is_empty()
        || xbootldr.as_ref().is_some_and(|p| p.file_system() == esp_fs)
        || fstab_has_boot()
    {
        return Ok(());
    }

    let esp_escaped = format!(
        r"dev-disk-by\x2dpartuuid-{}",
        esp_uuid.replace('-', r"\x2d")
    );

    write_unit(
        normal_dir,
        "boot.mount",
        &format!(
            r"[Unit]
Description=EFI System Partition Automount
Requires=systemd-fsck@{esp_escaped}.service
After=systemd-fsck@{esp_escaped}.service
After=blockdev@{esp_escaped}.target

[Mount]
What=/dev/disk/by-partuuid/{esp_uuid}
Where=/boot
Options=rw,nodev,nosuid,noexec,nosymfollow,fmask=0177,dmask=0077
"
        ),
    )?;
    write_unit(
        normal_dir,
        "boot.automount",
        r"[Unit]
Description=EFI System Partition Automount

[Automount]
Where=/boot
TimeoutIdleSec=120
",
    )?;
    link_unit(normal_dir, "local-fs.target.wants", "../boot.automount")?;

    if let Some(xbootldr) = xbootldr {
        let fs = match xbootldr.file_system() {
            "" => "no",
            fs => fs,
        };
        log(&format!(
            "Ignoring XBOOTLDR {}: {fs} file system, ESP is {esp_fs}",
            xbootldr.node
        ));
        symlink("/dev/null", normal_dir.join("efi.automount"))?;
        symlink("/dev/null", normal_dir.join("efi.mount"))?;
    }
    Ok(())
}

fn booted_esp_uuid() -> Option<String> {
    let variable = fs::read(LOADER_VAR).ok()?;
    // 4 bytes attributes, then UTF-16LE
    let text: Vec<u16> = variable
        .get(4..)?
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let uuid = String::from_utf16(&text).ok()?;
    let uuid = uuid.trim_end_matches('\0').to_lowercase();
    let valid = uuid.len() == 36 && uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
    valid.then_some(uuid)
}

fn fstab_has_boot() -> bool {
    let fstab = fs::read("/etc/fstab").unwrap_or_default();
    String::from_utf8_lossy(&fstab)
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split_whitespace().nth(1))
        .map(Path::new)
        .any(|path| path.starts_with("/boot") || path.starts_with("/efi"))
}
