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
