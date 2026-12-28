# Platform QA

Checklist for a release of PRism 2. Walk it before cutting the release tag, and file an issue for anything that fails.

The first part is the same on every platform and needs one platform only. The second part lists what each system does differently; run each platform's section on that system, and don't sign off without a full Windows run.

## Before you start

- [ ] Build the latest `main` with `pnpm tauri:build`; it finishes and leaves installers under `src-tauri/target/release/bundle/`.
- [ ] Run `pnpm check-version`, `pnpm typecheck` and `pnpm test`; all pass.
- [ ] Sign the default browser in to a throwaway GitHub account that hasn't approved PRism yet; the account is ready to use.
- [ ] Have a second GitHub account available for signing in as the wrong person.
- [ ] Have a repository with open pull requests the test account takes part in, including review threads, failed checks, conflicts and more than one reviewer.
- [ ] Have an organisation that restricts OAuth apps, with an open private pull request the test account takes part in.
- [ ] Have a copy of a version 1 database (`prism.sqlite`) and its app data folder ready for the version 1 check at the end.

## Same everywhere (one platform)

### Signing in

- [ ] On first start, choose **Sign in with GitHub**. PRism shows a code, and **Copy the code and open GitHub** copies it and opens the approval page in the default browser.
- [ ] Approve on GitHub. PRism signs in by itself and the account appears under **Settings -> Accounts**.
- [ ] Decline on GitHub. PRism says the request was declined and **Try again** gets a new code.
- [ ] Start again and choose **Cancel**. PRism returns to the start, and approving the old code afterwards doesn't connect an account.
- [ ] Leave a code alone for 15 minutes. PRism says the code expired and **Try again** gets a new code.
- [ ] Start a sign-in with the network off. PRism says GitHub can't be reached. Lose the network while a code is on screen; approving it once you're back online still connects the account.
- [ ] Connect an account that's already connected. PRism refuses and names the account.
- [ ] Choose **Sign in again** with the browser signed in to the second account. PRism refuses and names both accounts, and the account keeps syncing.
- [ ] Leave PRism syncing past 8 hours, including after the computer has been asleep. It keeps syncing without asking anyone to sign in.
- [ ] Let the computer sleep for a few minutes and wake it. PRism syncs within ten seconds of being back online, and doesn't say that GitHub has a problem.
- [ ] Revoke PRism on GitHub (**Settings -> Accounts -> Review access on GitHub**). The next sync shows **Sign in again**; signing in again resumes sync.
- [ ] With the restricted organisation's app approval missing, its private pull request stays hidden while everything else syncs. After an owner approves PRism, the pull request appears.
- [ ] Under **Settings -> Accounts**, choose **Add an account**, leave the name empty and continue. The account shows its login as its name. Repeat with a name, and choose **Rename**; the new name shows. Choose **Remove**; the dialog names the account and says it forgets its pull requests, what you've seen, done and archived, and the sign-in in the keychain, and that nothing changes on GitHub. Confirm, and the account disappears.

### Sync and its problems

- [ ] After the first sync, the line at the bottom of the sidebar says **Synced** and how long ago, and keeps counting.
- [ ] Choose **Sync now** or press Cmd+R (Ctrl+R on Windows and Linux). A sync runs at once and the time since the last sync resets.
- [ ] In **Settings -> Sync**, change **Look for changes on GitHub** to another interval, then to Manual. The interval applies without a restart, and Manual only syncs when you refresh.
- [ ] While a first sync loads pull requests, the inbox says **Getting your pull requests from GitHub** and shows progress such as **12 of 30 pull requests**.
- [ ] Turn the network off and choose **Sync now**. PRism keeps showing the last copy and says it's offline with the time that copy is from; it tries again with growing pauses. Turn the network back on; the next sync clears the message.
- [ ] Turn the network off for a few seconds and leave PRism alone. It says nothing: a sync that fails once is tried again after five seconds before PRism reports it.
- [ ] Let GitHub be unreachable because of a GitHub problem (**outage**). PRism says GitHub has a problem and keeps the last copy.
- [ ] Use up GitHub's rate limit, or use the `limited` demo state. PRism says GitHub is limiting requests and waits until the reset time; **Settings -> Sync** shows each account's points left and reset time.
- [ ] Revoke the sign-in on GitHub. The line at the bottom of the sidebar says **Signed out** and leads to the accounts, the banner names the account, and other accounts carry on syncing. Quit PRism and open it again: no notification about it lies over the window.
- [ ] Lock or break the system keychain, or use the `keychain` demo state. PRism says it can't read its saved sign-ins and resumes once the keychain is unlocked.
- [ ] Use the `unexpected` demo state. PRism says something went wrong while syncing and tries again soon.
- [ ] Make a pull request unreadable to the account, or use the `unreadable` demo state. PRism names the pull request it can't read, shows the rest, and offers **Review access on GitHub**.
- [ ] Remove an account while it syncs. The sync stops for that account, and the line at the bottom of the sidebar doesn't stay on **Sync failed**.
- [ ] Under **Settings -> Sync**, check **Last sync**: each account shows when it last synced and when it syncs again, unless it has a sign-in problem.

### Seen and done

- [ ] Open a pull request with a new dot. Its dot goes away, and the pull request stays in its section.
- [ ] Open a conversation that needs you and look at it for a moment. The dot on that conversation goes away; the conversation stays in the list.
- [ ] Reply to a conversation, react on GitHub, or have someone resolve the thread. After sync it leaves the list.
- [ ] Mark a conversation as done. It leaves the list, and comes back when someone writes again.
- [ ] Open a pull request you started a review on and haven't submitted. It has no dot, because you started it yourself.
- [ ] Review your own pull request, push a fix, or merge it. What it asked for leaves the list when the pull request changes.
- [ ] Archive an open pull request. It leaves the inbox and appears in **Archive**; take it out again and it returns.
- [ ] Archive two pull requests with `e`. Each gets a message that names it. Cmd+Z (Ctrl+Z on Windows and Linux) brings back the last one. The messages stay while the pointer rests on them, and go away a few seconds after it leaves, also when you closed one of them with the mouse.
- [ ] Under **Activity**, check **Everything** and **Still needs you**, and choose **Mark all as seen**. The page lists what needed you, day by day; marking all as seen clears the dots and the number on the app icon for what was listed.
- [ ] Let a merged or closed pull request stay untouched past the period under **Settings -> Sync -> Archive merged and closed pull requests**. It's in none of the lists, and moves to **Archive** then; with **Never** it doesn't.

### Guide and stats

- [ ] Open **Guide** at the foot of the sidebar. The numbers point at the parts of the sample row, in a wide and in a narrow window and in the compact density. Point at an explanation: its part gets an outline.
- [ ] In the inbox, point at each part of a row that has no words: the dot, the state, the icons of what it asks of you, the bar, the faces, the checks and the changed lines. A tooltip says what it means, also when the pointer comes from outside the row and stops right on it. It opens above the icon, or below where there's no room, and stays inside the window. Move up from the label to the title: the tooltip closes, and a click opens the pull request. Then scroll the list with the pointer at rest: no tooltip opens, and only the row under the pointer is highlighted.
- [ ] Choose **What the icons mean** above a list. Each icon looks the same as in the list, and **Open the guide** leads to the guide.
- [ ] Open **Stats** for the first time with an account that has merged and reviewed pull requests. The page says how many past pull requests it has loaded, and the numbers fill up. Quit PRism in the middle (with Cmd+Q on macOS, or **Quit PRism** in the icon's menu) and open the page again: it goes on where it stopped.
- [ ] Choose **7 days**, **30 days**, **3 months** and **12 months**. The numbers match a search on GitHub such as `is:pr is:merged author:@me merged:>2026-01-01`.
- [ ] Turn the network off and open **Stats**. The numbers are still there, and PRism says they may be out of date.
- [ ] Merge a pull request of yours on GitHub. It's counted after the next sync.
- [ ] Click a pull request in the list of the page. It opens next to it, or on GitHub if PRism no longer has it.

### Notifications for each kind of event

- [ ] Under **Settings -> Inbox and notifications**, turn on each of **Conversations**, **Reviews**, **Team reviews**, **Changes requested**, **Problems** and **Ready to merge**.
- [ ] Trigger each kind while PRism isn't the focused window: a mention, reply or comment; a review request and a new review request; a team review request; changes requested on your pull request; a failed check, conflict or blocking branch rule; and your pull request becoming ready to merge. Each one shows a desktop notification, puts a dot on the pull request, and adds to the number on the app icon.
- [ ] Turn one switch off and trigger that kind again. It still shows in the inbox, without a dot, without a notification, and without changing the number on the app icon.
- [ ] Turn **Desktop notifications** off and trigger a kind that is on. The dot and the number on the app icon still update, and no notification appears.
- [ ] Choose a notification. PRism focuses and opens that pull request at the place the notification was about, and the dot goes away.
- [ ] Do the same while the settings are open. The pull request opens next to the inbox.
- [ ] Switch to PRism without choosing a notification. No pull request opens.
- [ ] Check that the number on the app icon matches the number of pull requests with something new, updates as soon as you mark something seen or done, and disappears at zero.

### Settings

- [ ] Under **Settings -> Inbox and notifications**, drag a section to another place, and hide one. The row stays under the pointer and the others make room. Drag one by its name beyond both ends of the list: no text gets selected, and the page scrolls no further than the list. Escape puts it back. After a click on a handle, the up and down arrow keys move its section. Then choose **Back to the usual order**. The inbox follows the order, and hidden sections' pull requests still appear in the lists on the left. The view options of the inbox work the same.
- [ ] Change **Fold away pull requests without an update** to a shorter period. Older pull requests fold away under their section with a count, and **Show** opens them.
- [ ] Under **Settings -> Accounts**, look at an account whose sign-in GitHub rejected. The card and the banner say that GitHub doesn't accept it any more. **Sign in again** opens a dialog with a new code, and approving it resumes the sync.
- [ ] Under **Settings -> Repositories**, search for a repository and switch it on. Every open pull request in it, up to 200, appears under **Tracked**; switch it off and its pull requests leave **Tracked** at once. Choose refresh and the list updates.
- [ ] Under **Settings -> Appearance**, change **Theme**, **Text size**, **Density** and **Accent colour**. Each applies at once and is kept when PRism restarts.
- [ ] With the text size **Extra large** and the smallest window, go through every page, and open a pull request, a menu, a tooltip and a dialog. Nothing is cut off or covers something else. Drag a section in the settings, and in a wide window the divider beside an opened pull request: they stay under the mouse. After a restart the window opens in that size at once.
- [ ] Under **Settings -> About and updates**, check the version, commit, build date and platform, and choose **Check now**. PRism says it's up to date, or offers an update. With **Check for updates automatically** off, nothing is checked shortly after start; turn it on and restart, and a check runs shortly after start.
- [ ] With an update offered, choose **What's new**. The changelog opens. Choose **Install and restart**; PRism installs the update and restarts.
- [ ] Under **Settings -> About and updates**, choose **Report a problem** and **Source code**. They open GitHub in the default browser, not in PRism.

## macOS

Tested on the latest two major macOS versions. Test both Apple Silicon and Intel if you can.

### Installing and the first start

- [ ] Mount the `.dmg`. The window shows where to drag the app, and both names under the icons can be read in light and dark mode.
- [ ] Look at PRism's icon in the Dock, in Finder and in the title bar of the disk image, on a screen without Retina too. It's a dark tile with rounded corners, with no plate or line behind it.
- [ ] Drag PRism into Applications. It copies into Applications without an error.
- [ ] Launch a copy that a browser downloaded. macOS says that PRism was downloaded from the Internet and that Apple found no malicious software in it. Choose **Open**, and the window opens. The next start asks nothing.
- [ ] Move the window, open one of another app, then install an update with **Install and restart**. PRism restarts in the new version, in the same place and in front of the other windows, and the Dock shows it once. Neither macOS nor the keychain asks anything.

### Keychain

- [ ] Sign in and approve the account. The keychain asks nothing, and the account is connected.
- [ ] Quit PRism with Cmd+Q and start a build from source. The keychain asks, because macOS takes it for another app. Choose **Deny**. PRism says it doesn't have keychain access and doesn't crash.
- [ ] Open Keychain Access, delete the PRism entry for an account, and sync. PRism shows **Sign in again** for that account; signing in again with a new code resumes sync.
- [ ] Lock the login keychain and sync. PRism says the keychain is unavailable; unlocking it and syncing resumes.

### Notifications and clicks

- [ ] Start with notifications not yet allowed. Nothing asks for permission at launch or when a switch changes; the macOS prompt appears when the first notification fires.
- [ ] Deny notifications, then trigger an event. The dot and the number in the menu bar still appear, and macOS leaves out the number in the Dock. **Settings -> Inbox and notifications** says where to allow them. After allowing them there, the number in the Dock is back and the next event shows a notification.
- [ ] Allow notifications and trigger an event. The notification appears and choosing it opens the pull request at the right place.
- [ ] Let a few notifications go to Notification Centre, and choose them there: one while PRism runs, one after quitting PRism, one after starting it again, and one after an update. Each opens its pull request at the right place, and the second one starts PRism.
- [ ] Close the window with Cmd+W and trigger an event without switching to another app. A banner appears. Do the same with the window minimised. With the window open and focused, none appears.
- [ ] Quit PRism, open it again, close its window with Cmd+W and trigger an event without switching to another app. This first notification shows a banner too.

### Number on the app icon

- [ ] Trigger new activity. The Dock icon shows the number of pull requests with something new.
- [ ] Mark everything seen or done. The number updates at once and the badge disappears at zero.

### Links `prism://`

- [ ] With PRism running, open `prism://pr/<owner>/<repo>/<number>` in a browser. PRism focuses and opens that pull request.
- [ ] Quit PRism with Cmd+Q, then open the same link. PRism starts and opens that pull request once the window is ready.
- [ ] Open a link to a pull request PRism doesn't have. It opens on GitHub in the default browser.

### Window size and position

- [ ] Move and resize the window, close it, and open it again from the Dock. It returns in the same place and size. Do the same with the window maximised, and by quitting PRism and starting it again.
- [ ] Try to shrink the window below 980 by 640 pixels. It doesn't get smaller.
- [ ] Use the traffic-light buttons and full screen. They sit where macOS puts them, and green enters and leaves full screen cleanly.

### Theme

- [ ] With **Theme** set to **System**, change the macOS appearance between light and dark. PRism changes with it without a restart.
- [ ] Set **Theme** to **Light** and then **Dark**. Each overrides the system appearance and is kept after a restart.

### Scaling

- [ ] On a Retina display, check icons, text and the accent colour. They render crisply at the system scale.
- [ ] On an external display at 1x, check the same. There's no visible blur or layout change.
- [ ] Drag the window between displays at different scales. The layout stays intact.

### In the background

- [ ] Under **Settings -> Inbox and notifications**, in **In the background**, turn **Icon in the menu bar** off and on. With it on, the icon appears in the menu bar and shows how many pull requests have something new; with it off, it disappears.
- [ ] Look at the icon and its menu in light and dark mode. The number and the menu are readable in both.
- [ ] Click the icon. The menu opens with the newest pull requests that have a dot, 15 at most, and a line below them says how many more there are, such as **5 more**. Then comes a line for each section that needs you, in the order of the inbox, without the hidden and the empty ones, with the same number as in the inbox. Opening a section shows all its pull requests, with a dot on what's new, and what the inbox folds away comes last. Each row has the icon that says what's wanted, its title, and its repository and number at the end.
- [ ] Choose an entry in the menu. PRism opens that pull request at the place it's about. Choose **Sync now** and it syncs; with the network off, the menu says why PRism can't look for changes.
- [ ] Point at a row in the menu. Its tooltip says who wants what, and the icon of the selected row is white.
- [ ] Under **Settings -> Inbox and notifications**, in **In the background**, change **Layout**, **Rows**, **At the end of a row** and **Show at most** one at a time, and open the menu again. It has changed each time.
- [ ] Close the window. PRism keeps running, looking for changes and sending notifications. Quit it with Cmd+Q, or with **Quit PRism** in the icon's menu.
- [ ] Close the window while it's in full screen. It leaves full screen and closes; opening it again from the icon or the Dock shows it in the same place, out of full screen.
- [ ] Turn **Open PRism when you log in** on with the icon shown. Restart the Mac while PRism runs, once with **Reopen windows when logging back in** on and once with it off. PRism starts without its window both times, with its icon in the menu bar.
- [ ] Turn **Icon in the menu bar** off, keep **Open PRism when you log in** on, and log out and back in. PRism starts without its window, and its icon in the Dock opens it.
- [ ] Turn **Open PRism when you log in** off, then log out and back in with **Reopen windows when logging back in** off. PRism doesn't start.
- [ ] Turn PRism off in **System Settings -> General -> Login Items**, then come back to PRism's window. The switch is off.
- [ ] When macOS doesn't allow PRism to open at login, the switch is off and **Open System Settings** is beside it. Choose it, turn PRism on there, and come back: the switch is on and the button is gone.
- [ ] With PRism starting at login, install an update with **Install and restart**, then log out and back in. The new version starts at login, without its window.

## Windows

Tested on Windows 10 and Windows 11. Requires the WebView2 runtime; install it if Windows shows a prompt.

### Installing and the warning

- [ ] Run the `.msi`. Windows SmartScreen shows "Windows protected your PC"; choose **More info** then **Run anyway**, and the installer completes.
- [ ] Look at the pages of the `.msi` and of the setup `.exe` at 100% and 150% display scaling. Both show PRism's picture with smooth edges, and no text is cut off.
- [ ] Look at PRism's icon in the title bar, on the taskbar, in the Start menu and on the desktop, in light and dark mode. It's sharp at every size.
- [ ] Launch the installed app. WebView2 loads it cleanly and the window opens.
- [ ] Move the window, then install an update with **Install and restart**, once over the `.msi` and once over the setup `.exe`. PRism restarts in the new version, in the same place and in front of the other windows, and Windows lists it once under **Installed apps**. Write down whether SmartScreen warned again.

### Keychain

- [ ] Sign in and approve the account. Open `control /name Microsoft.CredentialManager` and confirm an entry exists under PRism for the account.
- [ ] Delete the PRism credential in Credential Manager and sync. PRism shows **Sign in again** for that account; signing in again with a new code resumes sync and puts the entry back.

### Notifications and clicks

- [ ] Trigger an event with notifications allowed. The notification appears in the Action Center without a permission prompt.
- [ ] Turn Focus Assist on and trigger an event. The notification honours it, and PRism keeps the dot and the number on the app icon.
- [ ] Choose a notification while it's on screen, and another one in the notification centre. PRism focuses and opens the pull request at the right place. Quit PRism and choose one that's still there. PRism starts and opens it.

### Number on the app icon

- [ ] Trigger new activity. The taskbar icon shows an overlay with the number of pull requests with something new.
- [ ] Have 100 or more pull requests with something new. The overlay shows "99+".
- [ ] Mark everything seen or done. The overlay updates at once and disappears at zero.

### Links `prism://`

- [ ] With PRism running, open `prism://pr/<owner>/<repo>/<number>` in a browser. The running copy focuses and opens that pull request.
- [ ] Quit PRism from the icon's menu, then open the same link. PRism starts and opens that pull request once the window is ready.
- [ ] Open a link to a pull request PRism doesn't have. It opens on GitHub in the default browser.

### Window size and position

- [ ] Move and resize the window, close it, and open it again with a click on its icon. It returns in the same place and size. Do the same with the window maximised, and by quitting PRism and starting it again.
- [ ] Try to shrink the window below 980 by 640 pixels. It doesn't get smaller.
- [ ] Minimise, maximise, close and snap the window with Win + arrows. They behave like native Windows controls and PRism keeps its layout.

### Theme

- [ ] With **Theme** set to **System**, change the Windows app mode in Settings -> Personalisation -> Colours. PRism changes with it without a restart.
- [ ] Set **Theme** to **Light** and then **Dark**. Each overrides the system app mode and is kept after a restart.
- [ ] Turn on a contrast theme in Settings -> Accessibility -> Contrast themes. PRism takes over its colours, and the bars, dots, switches, the current page and the focused row stay visible.

### Scaling

- [ ] At 1.5x and 2x display scaling, check icons, text and the accent colour. They render crisply.
- [ ] Drag the window from a 1.5x laptop screen to a 1x external display and back. The scale adjusts without a crash or a lost layout.

### In the background

- [ ] Under **Settings -> Inbox and notifications**, in **In the background**, check **Icon next to the clock** and its menu in light and dark mode. The icon shows how many pull requests have something new, and the number is readable at each display scale.
- [ ] Right-click the icon. The menu opens with the newest pull requests that have a dot, 15 at most, and a line below them says how many more there are, such as **5 more**. Then comes a line for each section that needs you, in the order of the inbox, without the hidden and the empty ones, with the same number as in the inbox. Opening a section shows all its pull requests, with the word **new** behind the title instead of a dot, and what the inbox folds away comes last. Each row has the icon that says what's wanted, its title, and its repository and number at the end.
- [ ] Choose an entry in the menu. PRism opens that pull request at the place it's about. Choose **Sync now** and it syncs; with the network off, the menu says why PRism can't look for changes.
- [ ] Under **Settings -> Inbox and notifications**, in **In the background**, change **Layout**, **Rows**, **At the end of a row** and **Show at most** one at a time, and open the menu again. It has changed each time.
- [ ] Click the icon. PRism opens its window.
- [ ] Close the window with the icon shown. PRism keeps running, looking for changes and sending notifications, and it says once after the first closing that it keeps running. Close it again and the message doesn't appear again. Quit it with **Quit PRism** in the icon's menu.
- [ ] Turn **Icon next to the clock** off. Closing the window now quits PRism, with no message about keeping running. Start PRism again; it has no icon, and closing it quits it again.
- [ ] Turn **Open PRism when you log in** on with the icon shown, then sign out and back in. PRism starts without its window, with its icon next to the clock.
- [ ] Turn **Icon next to the clock** off, keep **Open PRism when you log in** on, and sign out and back in. The login setting says **With its window, because its icon is turned off**, and PRism starts with its window.
- [ ] Turn PRism off in **Task Manager -> Startup apps**, then focus PRism's window. The switch is off. Turn it on there, focus PRism again, and the switch is on.
- [ ] With PRism starting at login, install an update with **Install and restart**, then sign out and back in. The new version starts at login, without its window, or with its window while the icon is off.

## Linux

Tested on the latest Ubuntu LTS and one rolling distribution such as Arch or Fedora, on X11 and Wayland. Requires WebKitGTK 2.40 or later and glibc 2.39 or later.

### Installing

- [ ] Run the `.AppImage`, or install the `.deb`, as [Install](https://prism.zeferinix.com/docs/install#linux) says. It starts without an OS-level warning.
- [ ] Open the `.deb` in the App Center or GNOME Software. It says what PRism does. After installing, GNOME Software shows PRism among the installed apps, with its name and icon.
- [ ] Look at PRism's icon in the app grid. It's a dark tile with rounded corners, with no white square behind it.
- [ ] Launch the installed app. The window opens and WebKitGTK loads the UI.
- [ ] Install an update with **Install and restart**, over the `.deb`, the `.rpm` and the AppImage. The system asks for your password for the first two. PRism restarts in the new version, and it's still the same kind of installation.

### Keychain

- [ ] Sign in and approve the account. The desktop's secret service (GNOME Keyring or KWallet) prompts for access; allowing it connects the account.
- [ ] Stop the secret service or lock it, then sync. PRism says the keychain is unavailable and names the fix; starting or unlocking it lets the next sync work.
- [ ] Remove the PRism entry from the keyring (`seahorse` on GNOME, KWalletManager on KDE) and sync. PRism shows **Sign in again**; signing in again resumes sync.

### Notifications and clicks

- [ ] Trigger an event. A notification arrives through the desktop's notification service (org.freedesktop.Notifications over D-Bus) without a permission prompt and respects do-not-disturb.
- [ ] Choose a notification on X11 and on Wayland. PRism focuses and opens the pull request at the right place.

### Number on the app icon

- [ ] On a desktop that listens for the Unity launcher signal (KDE Plasma's task manager and some GNOME Shell extensions), trigger new activity. The app icon shows the number of pull requests with something new and disappears at zero.
- [ ] On a desktop that doesn't listen for it, check the app. No badge appears and nothing else changes.

### Links `prism://`

- [ ] With PRism running, open `prism://pr/<owner>/<repo>/<number>` in a browser. The running copy focuses and opens that pull request on X11 and on Wayland.
- [ ] Quit PRism from the icon's menu, then open the same link. PRism starts and opens that pull request once the window is ready.
- [ ] Open a link to a pull request PRism doesn't have. It opens on GitHub in the default browser.

### Window size and position

- [ ] Move and resize the window, close it, and open it again from its icon or the launcher. It returns in the same place and size, except on Wayland, where only the desktop decides on the place. Do the same with the window maximised, and by quitting PRism and starting it again.
- [ ] Try to shrink the window below 980 by 640 pixels. It doesn't get smaller.
- [ ] Check the window controls and tiling shortcuts. Controls sit where GNOME or KDE expects them, and Super + arrows or Meta + arrows tile the window normally.

### Keyboard

- [ ] Click a pull request, close it with Esc and press `j` and `k`. The row with the focus has a ring around it and shows its buttons.

### Theme

- [ ] With **Theme** set to **System**, change the desktop colour scheme. PRism changes with it without a restart on GNOME (`prefers-color-scheme`) and KDE.
- [ ] Set **Theme** to **Light** and then **Dark**. Each overrides the desktop scheme and is kept after a restart.

### Scaling

- [ ] On a HiDPI display with fractional scaling (1.5x on Wayland), check icons, text and the accent colour. They render crisply.
- [ ] Drag the window between displays at different scales. The layout stays intact.

### In the background

- [ ] Under **Settings -> Inbox and notifications**, in **In the background**, check **Icon in the top bar or panel** and its menu in light and dark mode on KDE, Xfce, Cinnamon and Ubuntu. On GNOME it only appears with an extension such as AppIndicator.
- [ ] Right-click the icon. The menu opens with the newest pull requests that have a dot, 15 at most, and a line below them says how many more there are, such as **5 more**. Then comes a line for each section that needs you, in the order of the inbox, without the hidden and the empty ones, with the same number as in the inbox. Opening a section shows all its pull requests, with the word **new** behind the title instead of a dot, and what the inbox folds away comes last. Each row has the icon that says what's wanted, its title, and its repository and number at the end.
- [ ] On KDE, open a section of the menu right after the list has changed, once with X11 and once with Wayland. It stands beside the menu, not over it and not beyond the edge of the screen.
- [ ] On GNOME, open the menu right after the list has changed. The rows have the order of the inbox, and the arrow keys work. A section that's open stays open when only words in it change.
- [ ] Choose an entry in the menu. PRism opens that pull request at the place it's about. Choose **Sync now** and it syncs; with the network off, the menu says why PRism can't look for changes.
- [ ] Under **Settings -> Inbox and notifications**, in **In the background**, change **Layout**, **Rows**, **At the end of a row** and **Show at most** one at a time, and open the menu again. It has changed each time.
- [ ] On GNOME, lock the screen, unlock it and open the menu. Every line has its words, and choosing one works.
- [ ] Click the icon. PRism opens its window.
- [ ] Close the window with the icon shown. PRism keeps running, looking for changes and sending notifications, and it says once after the first closing that it keeps running. Close it again and the message doesn't appear again. Quit it with **Quit PRism** in the icon's menu.
- [ ] Turn **Icon in the top bar or panel** off. Closing the window now quits PRism, with no message about keeping running. Start PRism again; it has no icon, and closing it quits it again.
- [ ] On GNOME without the extension, keep the icon switch on and close the window. PRism quits, because the icon can't be seen. With **Open PRism when you log in** on, log out and back in: the window opens about 20 seconds after PRism started.
- [ ] Turn **Open PRism when you log in** on with the icon shown, then log out and back in. PRism starts without its window, with its icon in the top bar or panel.
- [ ] Turn **Icon in the top bar or panel** off, keep **Open PRism when you log in** on, and log out and back in. The login setting says **With its window, because its icon is turned off**, and PRism starts with its window.
- [ ] Turn PRism off in the desktop's startup settings, such as GNOME's Startup Applications or KDE's Autostart, then focus PRism's window. The switch is off. Turn it on there, focus PRism again, and the switch is on. The switch is also off when **Hidden=true** or **X-GNOME-Autostart-enabled=false** is in `~/.config/autostart/PRism.desktop`.
- [ ] With PRism starting at login, install an update with **Install and restart**, then log out and back in. The new version starts at login, without its window, or with its window while the icon is off.

## Updating from version 1

Use a copy of a version 1 database, not the only copy of a real one. The database is `prism.sqlite` in the app data directory from [Your data](https://prism.zeferinix.com/docs/your-data#database); version 2 creates `prism-v2.sqlite` beside it.

- [ ] Put the copied `prism.sqlite` in the app data folder with no `prism-v2.sqlite` there, then start PRism 2. PRism starts without an error, creates `prism-v2.sqlite`, and imports the github.com accounts, settings and tracked repositories from version 1.
- [ ] Check the accounts and tracked repositories in **Settings -> Accounts** and **Settings -> Repositories**. They match version 1, and the accounts sync using the existing keychain entries, or show **Sign in again** if GitHub rejects an old token.
- [ ] Check the settings that were carried over, such as notifications, archive period and update checks. They match version 1; a version 1 sync interval that was left at its default of five minutes becomes version 2's one minute, while a custom interval is kept.
- [ ] Compare the original `prism.sqlite` with its copy. It is unchanged, and still there.
- [ ] Quit PRism (with Cmd+Q on macOS, or **Quit PRism** in the icon's menu on Windows and Linux), change the copied `prism.sqlite` (for example add an account or track a repository), and start PRism again. Version 2 doesn't import it a second time; the accounts, settings and tracked repositories from the first import stay as they are.
- [ ] Check that everything else was fetched again. The inbox fills from GitHub, and what you'd seen, done or archived in version 1 isn't carried over.
