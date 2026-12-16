// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
// SPDX-FileCopyrightText: 2026 Harald Sitter <sitter@kde.org>
// SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

use std::env;

use crate::common::{Result, kmsg, os_release};

pub fn run() -> Result {
    if env::var("SYSTEMD_IN_INITRD").as_deref() != Ok("1") {
        return Ok(());
    }

    let os_release = os_release()?;
    let image_id = os_release.image_id().ok_or("no IMAGE_ID")?;
    let image_version = os_release.image_version().ok_or("no IMAGE_VERSION")?;
    // 6 is the info priority
    kmsg(&format!(
        "<6>kde-linux: Image ID: {image_id}; Image Version: {image_version}"
    ))?;
    Ok(())
}
