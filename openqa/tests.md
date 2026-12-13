### What's tested

#### Install test suite (`install-system`)

| Test | What it does |
|---|---|
| `common/bootup` | Powers on, checks UEFI screen, Plymouth, and live desktop loads |
| `common/system_settings/disable_screen_dim_and_screen_off` | Disables screen dim/off via kconfig so subsequent tests aren't interrupted |
| `common/basic_test` | Checks if the system is blessed and no services have failed |
| `common/network` | Checks that networking works; a non-loopback link is up with a routable IP and a default route, DNS resolves, and HTTPS to the internet works |
| `kdelinux-live/calamares_install` | Runs the Calamares installer and installs the system, fatal |
| `kdelinux/desktop/a11y` | Checks a base set of a11y functionality before installation in the live session and before the wizard in the Plasma Setup session |
| `common/bootup` | Powers on after install, checks Plymouth and Plasma Welcome screen appear |
| `kdelinux/desktop/plasma_setup` | Completes the Plasma initial setup wizard |
| `kdelinux/sddm/sddm_password_login` | Types password at SDDM, checks desktop or welcome screen loads |
| `kdelinux/desktop/plasma_welcome` | Runs through the Plasma Welcome screen via Selenium |
| `kdelinux/system_settings/configure_automatic_login` | Configures automatic login via System Settings using Selenium |
| `common/shutdown` | Executes `systemctl poweroff` and waits for shutdown |

#### Sanity test suite (`sanity-test`)

| Test | What it does |
|---|---|
| `common/bootup` | Powers on; checks Plymouth and desktop panel (kickoff icon) load |
| `common/basic_test` | Checks if the system is blessed and no services have failed |
| `common/network` | Checks that networking works; a non-loopback link is up with a routable IP and a default route, DNS resolves, and HTTPS to the internet works  |
| `kdelinux/system_settings/default_applications` | Verifies the set default applications, through mimetype and system settings. |
| `kdelinux/desktop/a11y` | Checks a base set of a11y functionality in the installed session |
| `kdelinux/desktop/panel` | Checks if apps can be launched from Kickoff search, Kickoff favorites, and the task manager. Checks if the correct apps are pinned to task manager. Ensures that the system tray works and displays entries. |
| `kdelinux/desktop/task_switcher` | Checks that Alt+Tab task switcher moves focus between windows. The switcher is not on the a11y bus and is a part of KWin, so check the active state of KDialog windows. |
| `kdelinux/desktop/create_file` | Creates a new text file on the desktop and verifies it appears. |
| `kdelinux/desktop/clipboard` | Checks that text copies and pastes between an application and the system clipboard. |
| `kdelinux/desktop/krunner` | Searches for and launches an application through KRunner. |
| `kdelinux/desktop/secret_service` | Verifies the Secret Service provider is ksecretd and works through KeepSecret. |
| `kdelinux/desktop/vaults` | Creates an encrypted Plasma Vault through its system tray applet. |
| `kdelinux/desktop/drkonqi` | Crashes an application and checks that DrKonqi produces a useful crash report. |
| `kdelinux/app/dolphin` | Does a smoke test for file management in Dolphin by creating a file, moving it to trash, then emptying trash. |
| `kdelinux/app/firefox` | Launches Firefox and checks that the Plasma Integration extension is active. |
| `kdelinux/app/package_compatibility_helper` | Checks the Package Compatibility Helper opens for an unsupported package type. |
| `kdelinux/app/discover_install` | Installs, launches, and uninstalls an application through Discover. |
| `kdelinux/system/polkit_rules` | Checks that elevation still needs authentication; neither the installed user nor an account outside wheel is authorised for run0's polkit action before anyone has authenticated. |
| `kdelinux/system/system_development` | Toggles developer mode and runs set-up-system-development to set up a kde-builder config file, checking each works. |
| `kdelinux/system/snapper` | Checks the snapper setup for the per-user home subvolumes; the files it needs in `/etc`, the home template, the config created on login, snapshots taken by the user, the config and snapshots going away with the user, and the home only if its removal was asked for. |
| `kdelinux/system/collect_logs` | Runs collect-logs and checks it produces a redacted `.tar.zst` archive. |
| `kdelinux/system/desktop_session_services` | Checks whether any essential process has ever crashed. Every crash that dumps core is recorded by systemd-coredump, so we ask coredumpctl and fail if any of the processes we care about show up. This test should be run at the very *end* of the test suite. |
| `common/shutdown` | Executes `systemctl poweroff` and waits for shutdown |

#### Upgrade test suite (`upgrade-system`)

| Test | What it does |
|---|---|
| `common/bootup` | Powers on previous build; checks Plymouth and panel load |
| `common/basic_test` | Checks if the system is blessed and no services have failed |
| `kdelinux/system/etc_mstack_preupgrade` | Simulates user actions on files in `/etc`, to prepare for `etc_mstack_postupgrade` |
| `common/network` | Checks that networking works; a non-loopback link is up with a routable IP and a default route, DNS resolves, and HTTPS to the internet works, fatal |
| `kdelinux/app/discover_upgrade` | Upgrades the system via Discover, fatal |
| `common/reboot` | Executes `systemctl reboot` |
| `common/bootup` | Checks new build boots correctly after upgrade |
| `common/basic_test` | Checks if the system is blessed and no services have failed |
| `kdelinux/system/etc_mstack_postupgrade` | Checks that etc-mstack does not override user changes to files in `/etc` |
| `common/shutdown` | Issues `systemctl poweroff` and waits for shutdown |

### TODO

- Bootability/upgradeability - UEFI boot menu shows both old and new system versions after an upgrade
- Lock screen - lock the session and unlock it with the user's password
- Clipboard - test outside of Qt apps and flatpaks (e.g. copy from Firefox, paste into LibreOffice Calc)
- Manual partitioning - add a Calamares installation flow and verify the resulting disk layout
- Ensure a new build can upgrade to an even newer one - see https://invent.kde.org/kde-linux/os-autoinst-distri-kdelinux/-/work_items/11. This is going to be weird to implement.
