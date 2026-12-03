# SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL
# SPDX-FileCopyrightText: 2026 Hadi Chokr <hadichokr@icloud.com>

# Only our own root partition and the ESP we booted from may be used.
# https://invent.kde.org/kde-linux/kde-linux/-/work_items/612

import os
import subprocess
import unittest
from pathlib import Path
from lib.sut import openqa_junit_xml

LOADER_VAR = Path('/sys/firmware/efi/efivars/LoaderDevicePartUUID-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f')


def _run(*args):
    return subprocess.run(args, capture_output=True, text=True, check=False).stdout.strip()


def _source(path, where='--mountpoint'):
    # noautofs: skip the automount entry stacked under the real mount
    return _run('findmnt', '--noheadings', '--nofsroot', '--output', 'SOURCE', '--types', 'noautofs', where, path)


def _same(a, b):
    return os.path.realpath(a) == os.path.realpath(b)


class PartitionDiscoveryTests(unittest.TestCase):
    def test_1_image_policy(self):
        self.assertIn('systemd.image_policy=', Path('/proc/cmdline').read_text())

    def test_2_root(self):
        root = _source('/')
        self.assertTrue(_same('/dev/gpt-auto-root', root), f'/ is {root}')
        partition = '/dev/gpt-auto-root-luks' if os.path.exists('/dev/gpt-auto-root-luks') else '/dev/gpt-auto-root'
        label = _run('lsblk', '--nodeps', '--noheadings', '--output', 'PARTLABEL', partition)
        self.assertTrue(label.startswith(('KDELinux', 'KDEOS')), f'root partition label is {label!r}')

    def test_3_boot(self):
        if not LOADER_VAR.exists():
            self.skipTest('no LoaderDevicePartUUID')
        uuid = LOADER_VAR.read_bytes()[4:].decode('utf-16-le').strip('\0').lower()
        os.listdir('/boot')  # trigger the automount
        boot = _source('/boot')
        self.assertTrue(_same(boot, f'/dev/disk/by-partuuid/{uuid}'), f'/boot is {boot or "not mounted"}, booted from {uuid}')
        self.assertFalse(_source('/efi'), '/efi is mounted')

    def test_4_home(self):
        # /home is a directory in @system
        home = _source('/home', where='--target')
        self.assertTrue(_same(home, _source('/')), f'/home is on {home}')


if __name__ == '__main__':
    openqa_junit_xml.run(PartitionDiscoveryTests, 'partition_discovery')
