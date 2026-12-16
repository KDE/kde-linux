// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
// SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

//! udev picks the root partition with the "newest" GPT label, so another OS's root can beat ours.
//! Prefer partitions our installer created, if any.

use std::{env, path::Path};

use crate::common::{Result, log, partitions};

const UUID_PROPERTY: &str = "ID_PART_GPT_AUTO_ROOT_UUID";

pub fn run() -> Result {
    let current = env::var(UUID_PROPERTY).unwrap_or_default();
    if current.is_empty() {
        return Ok(());
    }
    let node = env::args_os().nth(1).ok_or("no device given")?;
    let name = Path::new(&node).file_name().ok_or("not a device")?;
    let disk = Path::new("/sys/class/block").join(name);

    // systemd only picks the native root type
    let Some(root) = partitions(&disk).find(|p| p.uuid() == current) else {
        return Ok(());
    };
    let root_type = root.type_uuid();

    let ours = partitions(&disk).find(|p| {
        p.type_uuid() == root_type
            && (p.label().starts_with("KDELinux") || p.label().starts_with("KDEOS"))
            && !p.no_auto()
    });
    if let Some(uuid) = ours.map(|p| p.uuid())
        && uuid != current
    {
        log(&format!("using {uuid} instead of {current}"));
        println!("{UUID_PROPERTY}={uuid}");
    }
    Ok(())
}
