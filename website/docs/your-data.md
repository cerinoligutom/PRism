---
description: What PRism keeps on your computer, where, and who it talks to.
---

# Your data
<!-- also: privacy, telemetry, tracking -->

What PRism knows stays on your computer. There's no server of ours in between, no account with us, and nobody counts what you do.

## Who PRism talks to {#network}

GitHub, and nobody else:

- **For your pull requests**, with your sign-in.
- **For updates**, without it. PRism reads the number of the newest version from this website, which is on GitHub too, and downloads the new version from its releases.

## What it keeps {#database}

Your pull requests, what you've seen, done and archived, and your settings are in one file, `prism-v2.sqlite`:

| System | Folder |
| --- | --- |
| macOS | `~/Library/Application Support/com.zeferinix.prism/` |
| Windows | `%APPDATA%\com.zeferinix.prism\` |
| Linux | `~/.local/share/com.zeferinix.prism/`, or below `$XDG_DATA_HOME` if it's set |

## Your sign-in {#keychain}
<!-- also: token, credentials, password -->

It isn't in that file, and PRism writes it nowhere else. It's in your system's own place for passwords, with an entry for each account under `com.zeferinix.prism`:

- **macOS:** the keychain
- **Windows:** Credential Manager
- **Linux:** your desktop's keyring

## Remove everything {#remove}

1. In **Settings > Accounts**, choose **Remove** next to each account. That deletes its sign-in from the keychain too.
2. Quit PRism, and uninstall it as you do with other apps. With Ubuntu and Debian that's `sudo apt remove p-rism`.
3. Delete the folder from the table above.
4. If you like, [revoke PRism on GitHub](https://github.com/settings/applications).
