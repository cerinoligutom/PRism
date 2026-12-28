# Architecture

PRism copies what GitHub knows about your pull requests to your computer, works out what needs you, and shows it. This page describes how, and why it's built that way. The rules themselves are on the website, in [How PRism decides](https://prism.zeferinix.com/docs/rules).

## One direction

```
GitHub -> github -> store -> derive -> board -> window
          fetch     keep     decide    publish  show
                                         |
                                         |-> number on the app icon
                                         |-> icon in the menu bar
                                         '-> notifications
```

Data flows one way, and each step does one thing:

| Part | Does | Where |
| --- | --- | --- |
| `github` | Fetches facts and turns them into PRism's own types. | `crates/core/src/github` |
| `store` | Keeps the facts, and what you did in PRism, in SQLite. | `crates/core/src/store` |
| `derive` | Works out sections, asks, dots and stats from the facts. | `crates/core/src/derive` |
| `board` | Runs `derive` after every change and publishes the result. | `crates/core/src/board` |
| `sync` | Decides what to fetch and when, for each account. | `crates/core/src/sync` |
| `auth` | Signs in with GitHub and keeps tokens in the keychain. | `crates/core/src/auth` |
| App | The window, commands, notifications, the icon in the menu bar, the number on the app icon, opening at login and updates. | `src-tauri/src` |
| Window | Shows what `board` published. | `src` |

**`derive` is the only place that decides what needs you.** It's a pure function: facts, marks and settings go in, rows come out. It has no clock, no database and no network, so every rule has a plain test. The list, the dots, the number on the app icon, the icon in the menu bar, the counts in the sidebar and the notifications all read its result, so they can't disagree.

Everything except the app and the window is in the crate `prism-core`, which doesn't know about Tauri. It compiles in seconds and its tests need neither a window nor a network.

## Facts and choices

The database holds two kinds of data, and they're treated differently.

**Facts** come from GitHub and can always be fetched again. A pull request is stored as two JSON documents: a small one with everything `derive` needs, and a large one with the texts for the detail pane. The ones you opened or reviewed in the past have one small document each, only for the page Stats. When their shape changes, PRism raises the cache version and fetches them again, so the facts never need a migration.

**Choices** are yours: accounts, settings, tracked repositories, what you've seen, marked as done or archived. They're in ordinary tables, and those are migrated with care.

Each account has its own copy of a pull request, because two accounts can see different things in the same one. When you look at all accounts together, PRism shows the copy with the most to do.

Tokens are in the OS keychain and nowhere else.

## Sync

Each account syncs on its own, every minute by default, and also when you come back to the window after a while. GitHub could tell PRism about changes through webhooks, but those need a server that receives them. PRism has none, so that what it knows stays on your computer.

One round has five steps:

1. **Find.** One request runs all the searches: written by you, waiting for your review or your teams', involving you, reviewed by you. A second one lists the open pull requests of the repositories you track, up to 200 of each, the most recently updated first.
2. **Check.** For the pull requests that didn't change, one request for every 15 refreshes what changes without GitHub counting it as an update: checks, conflicts, the merge queue and resolved threads.
3. **Fetch.** New and changed pull requests are fetched in full, a few at a time. When a batch fails, its pull requests are tried one by one, so a single bad one can't stop the others.
4. **Tidy up.** Pull requests that no search returns any more were merged, closed, or no longer involve you. PRism looks each one up before it lets go of it.
5. **Publish.** `board` runs `derive`, and the window hears about it once.

Finding and checking 100 pull requests costs about 8 of the 5,000 points GitHub allows per hour, and fetching one in full costs about 1.

What can go wrong, and what happens then:

| Problem | What PRism does |
| --- | --- |
| No connection, or GitHub is down | Keeps showing the last copy and tries again after five seconds. If that fails too, PRism says so, with the time of the copy, and goes on trying with growing pauses. |
| The computer slept or changed networks | Syncs within ten seconds of waking up. Each round starts on a new connection, so one that died in between does no harm. |
| Rate limit | Waits as long as GitHub asks. Below 10% of the allowance it slows down by itself. |
| The sign-in no longer works | Asks you to sign in again. Other accounts carry on. |
| An organisation blocks PRism | Names the pull requests it can't read, and shows the rest. |
| One pull request can't be read | Keeps its last copy and tries again in the next round. |
| PRism is quit in the middle of a round | Nothing is half-written. The next round picks up where it stopped. |

### Past pull requests

The page Stats needs pull requests that the inbox let go of long ago. A second loop per account loads them, beside the rounds and only when the page asks for a time:

1. One search lists the pull requests you opened and one those you reviewed, by their last update. Whatever happened to a pull request in that time updated it then or later, so none is missing.
2. They're fetched newest first, 25 in one request and three requests at once. After each step PRism saves them, and how far back it knows everything. When it stops in the middle, the next attempt goes on from there.
3. From then on it fetches what was updated since the last look: at once when the inbox knows of a change, such as a merge, and otherwise at most every five minutes. Each time it looks a week further back than that, because GitHub's search can lag.
4. When GitHub can't deliver one pull request, the rest goes on without it, and PRism asks for it again at the next look. When three in a row fail, it takes that as an outage and stops.

It goes back 800 days at most, enough for 12 months and the 12 months before. It stops while less than a tenth of GitHub's allowance is left, because the inbox comes first.

`derive/work.rs` counts them when the page asks, as a pure function like the rest of `derive`. [Stats about your work](https://prism.zeferinix.com/docs/stats#counted) has the rules.

## The window

The window is a Vue app. It asks for the inbox when it opens and whenever `inbox-changed` arrives, and everything it shows comes from the database, so it's there at once and works offline.

The text size in the settings is the font size of the root. Styles are written in px of the default size and the build turns them into rem, so everything grows together, breakpoints included. The webviews' own zoom was the other way: in WebKit, breakpoints and measured widths don't match any more once the page is zoomed, and the demo in a browser couldn't use it.

It talks to the app through one interface, `src/api/backend.ts`. The types in `src/api/types.ts` are generated from the Rust ones, and a test fails when they're out of date. The same interface has a second implementation with made-up data, so `pnpm dev` runs in a normal browser without signing in.

Searching, filtering, sorting and saved views work on the rows that are already there, so they're instant.

The page Guide and "What the icons mean" explain what's on screen with the real components, fed by the real functions, so an icon or a colour there can't differ from the lists. Their sentences are in `src/lib/guide.ts`, one for each kind, and a new kind doesn't pass the typecheck without one. The tooltips of the icons show the same sentences, through `src/lib/tips.ts`. Whether a sentence is still true is up to whoever changes what it's about.

GitHub's HTML is cleaned before it's shown, links open in the browser, and the window can't navigate away from PRism.

## In the background

Closing the window doesn't quit PRism. It goes on looking for changes and sends notifications, because they matter most while you're doing something else. On macOS that's always so, as with other apps there, and Cmd+Q or **Quit PRism** in the icon's menu quits it. On Windows and Linux it's so while the icon can be seen. Without the icon nobody could open or quit PRism any more, so closing the window quits it. A notification says on those two that PRism keeps running, once, after the first closing.

The icon shows how many pull requests have a dot, and its menu lists them. [Notifications and the menu](https://prism.zeferinix.com/docs/notifications#menu) says what's in it. The menu is for a quick look, so it shows as many as it can in little room. The core decides what's in it in `board/shortlist.rs`, from the same result as everything else. It hands over everything in its order, with what the inbox folds away at the end, and the app decides how much of it fits (`src-tauri/src/tray/content.rs`). On macOS the rows are made with AppKit, because the menus of Tauri have no grey words at the end, no tooltips and no dots.

Opening PRism when you log in is off until you turn it on. The system keeps that setting and PRism asks for it each time, so it's the same switch as in the system's own settings. PRism then starts without its window. On Windows and Linux the window opens when the icon is turned off, or when none can be seen after 20 seconds, so that PRism never runs out of reach. macOS may open PRism twice at a login, first again with the apps that ran before and then as a login item. As long as the setting is on, the window stays closed both times.

When an account is signed out, a notification says so, because nobody may be looking at the window.

On Linux the icon needs a desktop that shows one. KDE, Xfce, Cinnamon and Ubuntu do. GNOME needs an extension such as AppIndicator. PRism makes the icon there with `ksni` instead of Tauri, because GNOME sometimes shows Tauri's icon without its menu, and Tauri would make the packages require a library PRism doesn't use.

## Links

`prism://pr/<owner>/<repo>/<number>` opens a pull request in PRism. If PRism doesn't have it, the link opens on GitHub.

Notifications on macOS and Windows carry a link of their own, `prism://open`, with the account, the pull request and what it asks of you. PRism makes them itself, because Tauri's plugin only knows for a while what a click opens: on Windows as long as the notification is on the screen, on macOS until PRism quits at the latest. With the link, a click also works in the notification centre, and it starts PRism when it was quit.

## From version 1

Version 2 has its own database file. On the first start it copies the accounts, settings and tracked repositories from version 1, and leaves that file as it was. Everything else is fetched again.

## Targets

| Target | Value |
| --- | --- |
| From start to the inbox | under 2 seconds |
| Showing 500 pull requests | under 500 ms |
| Memory with 500 pull requests and the inbox open | under 200 MB |
| GitHub allowance used per account | under 20% |
| Age of what's shown, 95th percentile | under 2 minutes |

It runs on macOS 13.3, Windows 10 and Linux with WebKitGTK 2.40, or anything newer.

## Not part of PRism

PRism only reads from GitHub. Commenting, reviewing and merging happen there, one click away. It doesn't show diffs beyond the lines a thread is about, and it works with github.com only.
