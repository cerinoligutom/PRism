---
description: Download PRism for macOS, Windows or Linux and install it.
---

<script setup>
import { data } from "../.vitepress/data/release.data";

const deb = data.files["linux-deb"].name;
const rpm = data.files["linux-rpm"].name;
const appImage = data.files["linux-appimage"].name;
</script>

# Install
<!-- also: setup, get started -->

Download PRism, install it, and sign in with GitHub. It's free, and there's no account with us.

## macOS {#macos}
<!-- also: Mac, Gatekeeper -->

PRism needs macOS 13.3 or later. It's signed, and checked by Apple.

<Downloads system="macos" />

1. Download the file for your Mac. **Apple menu > About This Mac** says whether it has an Apple chip or an Intel processor.
2. Open it, and drag **PRism** into **Applications**.
3. Open PRism. macOS says that it was downloaded from the Internet, and that Apple found no malicious software in it. Choose **Open**.

macOS doesn't ask again after an update that PRism installs.

## Windows {#windows}
<!-- also: SmartScreen, Defender -->

PRism needs Windows 10 or later, on a 64-bit Intel or AMD processor.

<Downloads system="windows" />

1. Download one of the two installers. The one for you alone doesn't need an administrator.
2. Double-click it. Windows says **Windows protected your PC**.
3. Choose **More info**, then **Run anyway**, and follow the installer.

Windows warns you because PRism isn't signed for Windows, so it can't tell who made it. It asks again for each version you download.

## Linux {#linux}

PRism needs glibc 2.39 or later, on a 64-bit Intel or AMD processor. Ubuntu 24.04, Debian 13 and Fedora 40 have it, and so does everything newer.

<Downloads system="linux" />

Open a terminal in the folder with the file, and use the command for your system.

**Ubuntu and Debian:**

```bash-vue
sudo apt install ./{{ deb }}
```

You can also open the file in Ubuntu's App Center. It calls the package "Potentially unsafe", as it does with every package from outside its store.

**Fedora, and others with `.rpm`:**

```bash-vue
sudo dnf install ./{{ rpm }}
```

`dnf` warns that it skipped its OpenPGP check, because PRism's package has no such signature.

**Any other, as an AppImage:**

```bash-vue
chmod +x {{ appImage }}
./{{ appImage }}
```

## Updates {#updates}

You only download PRism once. After that it updates itself, and keeps the kind of installation you picked:

1. Open **Settings > About and updates** and choose **Check now**.
2. When there's a newer version, choose **Install and restart**.

With **Check for updates automatically** PRism looks by itself, shortly after it starts and every 6 hours. A new version then shows up at the foot of the sidebar. Nothing is installed until you say so.
