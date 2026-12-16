// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
// SPDX-FileCopyrightText: 2025 Harald Sitter <sitter@kde.org>
// SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

use std::env;
use std::error::Error;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;
use std::process::Command;

fn main() -> Result<(), Box<dyn Error>> {
    let metadata = std::fs::metadata("/dev/gpt-auto-root")?;
    if !metadata.file_type().is_block_device() {
        return Err("gpt-auto-root is not a block device".into());
    }

    let workplace = Path::new("/run/kde-linux-rootfs-transition");
    if workplace.is_dir() {
        return Ok(());
    }

    std::fs::create_dir(workplace)?;

    // The system drive is not mounted yet, so look into it through our own mount
    run(Command::new("mount")
        .args(["-o", "rw,subvol=/", "/dev/gpt-auto-root"])
        .arg(workplace))?;

    let system = workplace.join("@system");

    if system.exists() {
        let home_is_subvolume = Command::new("btrfs")
            .args(["subvolume", "show"])
            .arg(system.join("home"))
            .output()?
            .status
            .success();

        // Leftovers of an interrupted run, home.v3old can be the only copy of the user data
        if home_is_subvolume
            || system.join("home.v3old").exists()
            || system.join("home.v3tmp").exists()
        {
            run(Command::new("/usr/lib/btrfs-migrator").arg(workplace))?;
        }

        run(Command::new("umount")
            .args(["--recursive", "--lazy"])
            .arg(workplace))?;

        return Ok(());
    }

    dotenvy::from_path("/etc/os-release")?;
    let image_version = env::var("IMAGE_VERSION")?;
    let image = format!("kde-linux_{image_version}.erofs");

    if !workplace.join(&image).exists() {
        println!("{image} does not exist on root partition. Aborting transition.");
        run(Command::new("systemctl").arg("reboot"))?;
        return Err(format!("{image} is missing").into());
    }

    run(Command::new("/usr/lib/btrfs-migrator").arg(workplace))?;
    run(Command::new("umount")
        .args(["--recursive", "--lazy"])
        .arg(workplace))?;

    Ok(())
}

fn run(command: &mut Command) -> Result<(), Box<dyn Error>> {
    let status = command.status()?;
    if !status.success() {
        return Err(format!("{command:?} failed: {status}").into());
    }
    Ok(())
}
