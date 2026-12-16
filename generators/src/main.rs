// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
// SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

//! One binary for everything, the name it is called by decides what it does.

use std::process::ExitCode;

mod common;
mod gpt_auto_root;
mod live;
mod mount;
mod os_release;

fn main() -> ExitCode {
    let result = match common::program_name().as_str() {
        "00-kde-linux-os-release" => os_release::run(),
        "kde-linux-gpt-auto-root" => gpt_auto_root::run(),
        "kde-linux-live-generator" => live::run(),
        "kde-linux-mount-generator" => mount::run(),
        _ => Err("unknown program name".into()),
    };
    if let Err(error) = result {
        common::log(&error.to_string());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
