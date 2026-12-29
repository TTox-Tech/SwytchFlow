# Install and remove

There is no public release yet. The files are built by the `installers` run on GitHub: open the newest one under
[Actions](https://github.com/TTox-Tech/SwytchFlow/actions/workflows/installers.yml) and take `SwytchFlow-linux` or
`SwytchFlow-windows` at the bottom of its page. You need to be signed in to GitHub, and files are kept for 14 days.

| Your computer | File | Install |
|---|---|---|
| Ubuntu, Debian, Mint | `.deb` | `sudo apt install ./SwytchFlow_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./SwytchFlow-*.rpm` |
| CachyOS, Arch, others | `.AppImage` | `chmod +x SwytchFlow_*.AppImage`, then open it. Nothing is installed |
| Windows | `-setup.exe` | Open it. It installs for you alone and needs no administrator |

**Windows shows a blue warning.** The files are not signed yet. Check the file first (below), then choose
"More info" and "Run anyway".

**Check a file.** Compare it with the `SHA256SUMS` file next to it: `sha256sum --check --ignore-missing SHA256SUMS-linux`
on Linux, `Get-FileHash FILE` in PowerShell on Windows.

**Update.** Install the newer file over the old one. A copy of the records is made before their format changes.

## Remove

`sudo apt remove swytch-flow`, `sudo dnf remove swytch-flow`, delete the AppImage, or use "Installed apps" on Windows.

Your records stay on the computer, so that installing again brings them back. To erase them too, delete this folder:

- Linux: `~/.local/share/swytchflow`
- Windows: `%APPDATA%\TTox\SwytchFlow`

Make a backup in Settings first if you may need them. Without it they can't be brought back.

## Set up a connection

Open Settings and choose Swytchcode. An existing installation shows its version in
Settings. Choose Use existing Swytchcode, then Sign in with browser. Finish in your
normal browser. If it did not open, use the link in the app. Cancel stops the window
waiting. Each connected service will need its own grant.

When the program is missing, choose Install Swytchcode. SwytchFlow selects the
Linux or Windows package for x64 or ARM64, checks the release digest, and saves a
private executable under the app data folder in tools. You need internet and write
access. Check again also works if IT provided the program. An administrator override
takes precedence. A damaged bundled file needs an app repair.

In Settings, Assistant, choose Hermes or OpenClaw. Confirm an existing program before
switching. Detection checks names and file metadata. A running gateway still needs
its own connection check. On supported Linux desktops the installer asks permission.
Other detected tools appear for reference only. Checking again runs no model request.
