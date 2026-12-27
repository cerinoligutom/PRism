# The inbox

The inbox shows every open pull request that involves you, in the section that says what happens next. Each pull request is in one section only, and each row lists what it asks of you: who, where and since when.

## Sections

A pull request is in the first section that fits. For one of yours:

| Order | Section | When |
| --- | --- | --- |
| 1 | Merging | It's in the merge queue. |
| 2 | Needs action | It isn't a draft, and changes were requested, a check failed, it has conflicts, you started a review on it and haven't submitted it, or a branch rule is all that's left in the way. |
| 3 | Needs your reply | Someone is waiting for your answer in a conversation. |
| 4 | Your drafts | It's a draft. |
| 5 | Ready to merge | It's approved, or needs no approval and nobody was asked. Checks passed and there are no conflicts. |
| 6 | Waiting for review or checks | Everything else. |

For someone else's:

| Order | Section | When |
| --- | --- | --- |
| 1 | Needs your review | You were asked to review, or you started a review and haven't submitted it. |
| 2 | Needs your reply | Someone is waiting for your answer in a conversation. |
| 3 | Needs your teams' review | One of your teams was asked to review. |

Anything else someone else wrote isn't in the inbox. You find it under "Involves me" or "Tracked".

A pull request is yours when you wrote it, or when a bot wrote it and it's assigned to you. If you were also asked to review the bot's work, it counts as someone else's until you have.

These are GitHub's inbox sections with "Needs your reply" added. PRism differs from GitHub in five places:

- "Ready to merge" means it can be merged now. GitHub also lists approved pull requests that have checks running or a branch rule in the way.
- When you ask someone to review again after they requested changes, it's their turn, so the pull request moves from "Needs action" to "Waiting for review or checks".
- In a repository where you can't merge, an approved pull request is waiting for a maintainer.
- A check counts by its latest run. GitHub shows a pull request as failed when a run was cancelled, even if a newer one passed. A run that was skipped doesn't replace one that ran.
- After a push, checks have two minutes to start. Until then a pull request without checks is waiting for them, and not ready to merge.

The order of the sections on the page is up to you, and so is which ones are shown. In the view options of the inbox and in the settings, drag a section to move it, or switch it off. Neither changes which section a pull request is in.

Each section starts with the pull request that asked something of you last, and that time is on the row. Labels, bots and pushes change nothing about it. Where nothing is asked of you, such as in "Your drafts", the one updated last comes first.

**Open all** at the right of a section opens its pull requests on GitHub, each in a tab of its own. PRism asks first when that's more than 15.

## Conversations

Each review thread is a conversation, and so is everything outside the threads: the description, the general comments and the review summaries.

A conversation needs you when someone wrote something after you last took part, and one of these is true:

- They mentioned you.
- It's a review thread you're in.
- It's on your pull request.

You take part by writing a comment, submitting a review, or reacting with an emoji. A reaction is enough of an answer to "done, thanks". On someone else's pull request, a review you submit answers everything that was written before it, in the threads too.

Three things don't count:

- Resolved threads, unless someone writes in one after it was resolved.
- Bots outside review threads, unless they mention you.
- The summary of a review that approves or requests changes, unless it mentions you. PRism shows it with the approval or the request.

If you've joined someone else's pull request, new general comments there show up too, but only until you've seen them.

## Seen and done

Something new has a dot. The dot goes away when you've seen it: opening a pull request is enough for what's about the pull request itself, and a conversation has to be on screen for a moment. What it asks of you stays in the list, because looking at a question doesn't answer it.

A conversation leaves the list when you reply, react, or someone resolves the thread on GitHub. If no answer is needed, mark it as done. It comes back when someone writes again.

Everything else leaves the list when the pull request changes: you review it, push a fix, or merge it.

## What gets a dot

The dot, the numbers on PRism's icons and the notifications always go together. In the settings you choose what they're for:

| Setting | What it's for | Default |
| --- | --- | --- |
| Conversations | Mentions, replies and comments that wait for you | On |
| Reviews | Someone asks for your review, or for another look after changes | On |
| Team reviews | One of your teams is asked to review | Off |
| Changes requested | Someone requests changes on your pull request | On |
| Problems | Failed checks, conflicts, or a branch rule that blocks your pull request | On |
| Ready to merge | Nothing is left but to merge your pull request | On |

What's off still shows in the inbox, without a dot. So does a review you haven't submitted, because you started it yourself.

The icon in the menu bar, which is next to the clock on Windows and in the top bar or panel on Linux, shows how many pull requests have a dot. On macOS a click opens its menu. On Windows and Linux a click opens the window, and a right click the menu.

The menu starts with the pull requests that have a dot, the newest first, 15 at most. The others open from a line below, such as "5 more". Then comes a line for each section that needs you, in the order of the inbox and with the same number, without the hidden and the empty ones. It opens the pull requests of the section, with a dot on what's new. What the inbox folds away comes last. A menu that opens this way has room for 30 pull requests, and its last line opens PRism for the rest.

A pull request has one line: the icon that says what's wanted, its title, and its repository and number at the end. On macOS, pointing at it shows who wants what. The menus of Windows and Linux have no tooltips and no dots, so the word "new" stands behind the title instead of a dot. Choosing a pull request opens it at the place it's about. The menu also has **Sync now** and **Quit PRism**, and says why PRism can't look for changes when it can't.

The menu is for a quick look, so it shows as many pull requests as it can in little room. The settings under **Settings -> Inbox and notifications**, in **In the background**, change it:

| Setting | What it's for | Default |
| --- | --- | --- |
| Layout | Folded shows what's new on top and a line for each section that opens its pull requests. Sections shows the sections of the inbox, with what's new marked. List shows what's new first, then what waits for you | Folded |
| Rows | One line has the title and a few words at the end. With two lines, the second one says who wants what, and where. On Windows and Linux, which have only one line, the choices are Short and Full | One line on macOS, Short on Windows and Linux |
| At the end of a row | The few words of a row with one line: the repository and number, the person, the age or nothing | Repository and number |
| Show at most | How many pull requests the menu shows at once. The others open from a line below, such as "5 more". On GNOME it's fewer on a small screen, because the menu can't scroll there | 15 pull requests |

## State, label and colours

The icon in front of a title is the state on GitHub, in GitHub's shapes and colours: open, draft, in the merge queue, merged or closed. It says nothing else.

The label below the title says where the pull request stands, and since when. It's the first of these that fits:

| Order | Label | When |
| --- | --- | --- |
| 1 | Merged, Closed | It's over. |
| 2 | Queued | It's in the merge queue. The label has its place. |
| 3 | Draft | It's a draft. |
| 4 | Conflicts | It has conflicts with the branch it's meant for. |
| 5 | Changes requested | A reviewer requested changes, and wasn't asked to look again since. |
| 6 | Ready to merge | It's yours, and nothing is left but to merge it. |
| 7 | Approved | It's approved. When something is still missing, the tooltip says what. |
| 8 | In review | Someone has reviewed it. Bots don't count. |
| 9 | Ready for review | Nobody has reviewed it yet. |

A colour means the same everywhere: your accent colour is something new or a conversation that waits for you, blue is a review, green is done, red is in the way or closed, amber is under way or has waited for a week, purple is merged, and grey is a draft or nothing to do. Lines added are green and lines removed are red, as on GitHub.

The app explains itself. Point at an icon, a label, a bar or a face, and a tooltip says what it means. The page Guide, at the foot of the sidebar, goes through a row part by part and shows every icon, label, colour and count with what it means. "What the icons mean" above each list has the short version.

## Search

The inbox, every list and the archive have a search field. Each word has to be in the title, the repository, the author, the branch or the number. Filters narrow it down:

| Filter | What it finds |
| --- | --- |
| `author:ada` | Written by this person |
| `reviewer:ben` | This person or team was asked to review, or has reviewed |
| `repo:web`, `repo:acme/web` | In this repository |
| `label:bug` | With this label |
| `is:new` | With a dot |
| `is:draft`, `is:changes`, `is:approved`, `is:queued` | Drafts, with changes requested, approved, in the merge queue |
| `is:failing`, `is:running` | At least one check failed, or is still running |
| `is:conflicts` | With conflicts |
| `is:unresolved` | With open threads |
| `is:unassigned` | Nobody was asked to review it, and nobody did |
| `is:stale` | Without an update for a week |

A part of a name is enough, so `repo:web` finds `acme/web-tools` too. In quotes it has to be the whole name: `repo:"web"`, `label:"good first issue"`. A minus in front turns a word or a filter around: `-label:dependencies`.

In a list, "Save as view" keeps the search, the groups and the order as a view in the sidebar.

## Archive

A pull request that was merged or closed leaves the lists. After 30 days without an update it moves to the archive, and 60 days later PRism deletes it. The number of days is a setting. With "Never" it isn't archived, and PRism deletes it a year after its last update.

You can archive an open pull request yourself. It stays there until you take it out.

## Keyboard

| Key | What it does |
| --- | --- |
| `j` and `k`, or the arrows | Move through the list |
| `Enter` and `Esc` | Open and close the pull request next to the list |
| `o` | Open it on GitHub |
| `Shift+O` | Open all pull requests of its group on GitHub |
| `d` | Mark a conversation as done: the one with the focus, otherwise the first |
| `e` | Archive it |
| Cmd+Z, on Windows and Linux Ctrl+Z | Take back the last `d` or `e`, as long as its message is on screen |
| `/` | Search or filter. `Enter` goes to the first result. |

`?` lists all of them.

With the mouse, a click opens a pull request next to the list. With Cmd held down, on Windows and Linux Ctrl, it opens on GitHub. So does a middle click.
