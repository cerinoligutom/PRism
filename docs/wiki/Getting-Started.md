# Getting Started

How to install PRism, sign in, and find what it keeps on your computer. To run it from source, see [DEVELOPMENT.md](https://github.com/cerinoligutom/PRism/blob/main/DEVELOPMENT.md).

## Install

Download the file for your system from the [Releases page](https://github.com/cerinoligutom/PRism/releases). The newest version is at the top, and its files are under **Assets**. `X.Y.Z` below stands for its number.

### macOS

PRism needs macOS 13.3 or later.

1. Download the `.dmg` for your Mac. **Apple menu -> About This Mac** says which chip or processor it has.
   - **Apple silicon:** `PRism_X.Y.Z_aarch64.dmg`
   - **Intel:** `PRism_X.Y.Z_x64.dmg`
2. Open the `.dmg` and drag **PRism** into **Applications**.
3. Open PRism. macOS says that it was downloaded from the Internet, and that Apple found no malicious software in it. Choose **Open**.

macOS doesn't ask again after an update that PRism installs.

### Windows

PRism needs Windows 10 or later, on a 64-bit Intel or AMD processor.

1. Download one of the two installers:
   - **For you alone:** `PRism_X.Y.Z_x64-setup.exe`. It doesn't need an administrator.
   - **For everyone on the computer:** `PRism_X.Y.Z_x64_en-US.msi`.
2. Double-click it. Windows SmartScreen shows **"Windows protected your PC"**, because PRism isn't signed for Windows.
3. Choose **More info**, then **Run anyway**, and follow the installer.

SmartScreen asks again for each version you download.

### Linux

PRism needs glibc 2.39 or later, on a 64-bit Intel or AMD processor. Ubuntu 24.04, Debian 13 and Fedora 40 have it, and so does everything newer.

**Ubuntu and Debian:**

```bash
sudo apt install ./PRism_X.Y.Z_amd64.deb
```

You can also open the file in Ubuntu's App Center. It calls the package "Potentially unsafe", as it does with every package from outside its store. To remove PRism, use the name of its package: `sudo apt remove p-rism`.

**Fedora and others with `.rpm`:**

```bash
sudo dnf install ./PRism-X.Y.Z-1.x86_64.rpm
```

`dnf` warns that it skipped its OpenPGP check, because PRism's package has no such signature.

**Any other, as an AppImage:**

```bash
chmod +x PRism_X.Y.Z_amd64.AppImage
./PRism_X.Y.Z_amd64.AppImage
```

## Updates

You only need the Releases page once. In **Settings -> About and updates**, choose **Check now**, and then **Install and restart** when there's a newer version. PRism keeps the kind of installation you picked. With **Check for updates automatically** it looks by itself, and still asks before it installs anything.

## Sign in

1. On the welcome page, choose **Sign in with GitHub**. PRism shows a short code.
2. Choose **Copy the code and open GitHub**, and paste the code on the page that opens. GitHub uses the account your browser is signed in to, so switch there first if you want another one.
3. Approve PRism there. It then signs you in by itself.

If the code expires before you approve it, start again to get a new one.

PRism asks for:

- **`repo`** to read pull requests in private repositories. GitHub has no read-only version of it, so you approve write access too. PRism never writes to GitHub: replying, reviewing and merging happen there.
- **`read:org`** to read which teams were asked to review.
- **`offline_access`** to stay signed in without asking you again.

The sign-in is kept in the system's keychain and renews itself. You have to sign in again if you revoke PRism on GitHub, or leave it closed for six months. **Settings -> Accounts -> Review access on GitHub** opens the page where you can check or revoke its access.

Some organisations restrict which apps may see their repositories, or use single sign-on. Both can hide their private pull requests from PRism, and the [FAQ](FAQ#why-are-some-of-my-organisations-pull-requests-missing) says what to do.

## More accounts and repositories

**Settings -> Accounts -> Add an account** signs in to another account. PRism shows the pull requests of all accounts together. Pick one in the sidebar to see only its own.

Every pull request that involves you is in PRism by itself. To see the other open ones of a repository too, switch it on in **Settings -> Repositories**. They're under **Tracked** in the sidebar.

## Links

A link such as `prism://pr/<owner>/<repo>/<number>` opens that pull request in PRism, or on GitHub if PRism doesn't have it.

## Your data

PRism keeps your pull requests, what you've seen, done and archived, and your settings in a database on your computer, `prism-v2.sqlite`:

- **macOS:** `~/Library/Application Support/com.zeferinix.prism/prism-v2.sqlite`
- **Windows:** `%APPDATA%\com.zeferinix.prism\prism-v2.sqlite` (usually `C:\Users\<you>\AppData\Roaming\com.zeferinix.prism\prism-v2.sqlite`)
- **Linux:** `$XDG_DATA_HOME/com.zeferinix.prism/prism-v2.sqlite`, or `~/.local/share/com.zeferinix.prism/prism-v2.sqlite` when `XDG_DATA_HOME` isn't set

Your sign-in isn't in there. It's in the keychain, under `com.zeferinix.prism`.

On its first start, PRism imports the accounts, settings and tracked repositories from version 1's `prism.sqlite` in the same folder. The [FAQ](FAQ#what-happens-to-the-data-of-version-1) says what it takes over.

## Troubleshooting

PRism writes a log to `prism.log` in these folders:

- **macOS:** `~/Library/Logs/PRism/prism.log`
- **Windows:** `%LOCALAPPDATA%\PRism\Logs\prism.log` (usually `C:\Users\<you>\AppData\Local\PRism\Logs\prism.log`)
- **Linux:** `$XDG_CACHE_HOME/PRism/prism.log`, or `~/.cache/PRism/prism.log` when `XDG_CACHE_HOME` isn't set

When it's larger than 1 MB at a start, PRism renames it to `prism.old.log` and begins a new one. The log has no tokens and no text from pull requests. An error from GitHub can name an organisation, so read the lines before you paste them into an issue.

If something doesn't work and the [FAQ](FAQ) doesn't help, open an [issue](https://github.com/cerinoligutom/PRism/issues/new/choose) with the bug report template.
