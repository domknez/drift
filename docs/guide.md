<div align="center">

<img src="../assets/icon/drift-1024.png" width="96" alt="drift icon">

# Using drift

Everything drift does, in detail. To install it, see the [README](../README.md#install).
To build it or work on it, see [Build](../README.md#build).

**Start:** [Signing in](#signing-in) · [The window](#the-window)

**Talking:** [Chats and channels](#chats-and-channels) · [Writing](#writing) · [Search](#search) · [Notifications](#notifications)

**More:** [Calendar and meetings](#calendar-and-meetings) · [People and status](#people-and-status) · [Saved and reminders](#saved-and-reminders) · [Light on the machine](#light-on-the-machine)<br>
[Settings](#settings) · [Privacy](#privacy) · [Shortcuts](#shortcuts)

</div>

## Signing in

**Sign in with Microsoft** opens a small window with Microsoft's own sign-in page, MFA
included. The sign-in is kept in the system keychain (macOS Keychain, Windows Credential
Manager, Secret Service) and renewed on its own.

| | |
|---|---|
| **Work or school account** | everything: chats, channels and teams, the calendar, search, status, files |
| **Personal account** | *Use a personal account* on the sign-in page: Teams for personal use with a personal Microsoft account (outlook.com, hotmail.com, live.com, or any address signed up as a Microsoft account). Chats, messages, pictures and notifications work. Teams, the calendar, search, status and files are for work and school accounts only for now, and new messages come by polling (Teams for personal use doesn't push them) |

drift signs in with the Teams web client's public client id, so no app registration and
no administrator are needed. Your organisation's policies apply to drift as they do to
any Teams client.

## The window

- **Tabs, not clutter:** Activity, Chats, Teams and Calendar in the top bar, with counts
  of what's unread. The meeting on now (or next today) sits beside them with *Join*
- **One list for what's going on:** chats and channels together, newest first, each
  with its newest message and the time. Chips narrow it to unread chats, people,
  meetings or saved messages, and the search field to a name
- **Pin and unpin** chats and channels from their right-click menu
- **Side by side:** *Open beside* in a conversation's right-click menu shows it next to
  the open one. A click in it brings it forward to write in, and the other goes beside
- **Quick switcher** (⌘T) to jump to any chat, channel or tab
- **Activity:** who mentioned you or replied, what they wrote and where. A click opens
  that very message, marked (in its thread if it's a reply)
- **Live:** new messages arrive as they're sent, pushed by Teams
- **Read here, read in Teams:** opening a conversation marks it read for Teams too
- **Drafts:** what you leave half-written stays with its conversation, also after a
  restart. A *New messages* line marks where unread messages start

## Chats and channels

- **Chats as bubbles:** others' on the left with their picture, yours on the right.
  Runs of messages share one bubble group, with a day pill between days
- **Channels with threads:** posts as bubbles with a link to their thread, which opens
  beside the channel for reading and replying
- **Messages as written:** bold, italics, strikethrough, code, tables, quotes, links,
  mentions and emoji, with reactions under them. Code blocks come in colour. Cards from
  bots and connectors (pull requests, alerts) show as one compact row that opens its link
- **Right-click a message** to react, reply with a quote, reply in its thread, copy it,
  open its link, save it or be reminded of it. Your own also to edit or delete. Click a
  reaction to add yours (or take it back), or react with any emoji (☺ in the bar over a
  message). Reactions and emoji are Teams' own, in colour
- **Pictures** in messages, and your organisation's own emoji in messages and reactions
- **Link previews:** a link in a message gets its page's title, summary and picture
  under it, read by drift straight from public https pages (never one on your own
  network). Off in Settings
- **Links open where you want:** in your desktop's default browser, or with a command set
  in Settings → Layout (*Open links with*), such as a browser's work profile. The link
  goes at the end of the command, or where `%s` is
- **Files** shared in messages open in the browser
- **Pinned messages** in a strip under the conversation's header: click it to go to the
  message, or open the list of all of them
- **Who has read it:** *Seen by* under your last message, and in group chats the names
  in a message's menu
- **In a conversation:** see who's in it (or who wrote in a channel) and open your chat
  with them
- **Message requests:** *Accept* makes it a chat like any other, *Block* mutes it and
  hides it here for good. Teams itself isn't told, so *Open in Teams* stays for blocking
  them there

## Writing

- **Markdown as in Teams:** `**bold**`, `*italic*`, `~~strike~~`, `` `code` ``, code
  blocks, lists, `>` quotes and links
- **The formatting bar** (the A by the box) puts formatting around what's selected, and
  asks for a link's text and address. ⌘B, ⌘I and ⌘⇧X while typing
- **`@` to mention** a colleague, `:name:` for one of your organisation's emoji
- **Emoji** from Teams' whole set or your organisation's own, by category or searched by
  name, the ones you used lately first
- **Pictures:** attach them, drop them on the window, or paste a screenshot. Links in
  pasted text are kept
- **Edit and cancel:** ↑ in an empty box edits your last message, Esc cancels a quote or
  an edit
- **Enter or ⌘Enter** to send, as you choose in Settings

## Search

Typing in the search field (⌘K) narrows the list to names, and after a moment finds
messages too, in all your chats and channels as Teams' search does, with what you typed
marked. A click opens that message.

**Find in a conversation** (⌘F): every match marked, the list of them beside the
conversation, ↑ ↓ (or Enter, Shift+Enter) to go from one to the next.

## Notifications

- **For new messages** in your chats and meeting chats, and for mentions and replies
  (Activity), with a sound of drift's own. A click opens the conversation
- **Per conversation:** channels you pick (*Notify about every post*) notify for every
  post. Chats you pick (*Notify only for mentions*, marked @ in the list) notify only
  when you're @mentioned, muted ones too. Muted chats and the one on screen stay quiet
- **Keywords** (your name, a project's) notify wherever they're written, in any channel
  or muted chat
- **Quiet:** pause notifications for an hour or until tomorrow from the menu under your
  picture, or keep quiet hours (18:00 to 08:00 and weekends, say) in Settings
- **Meeting reminders** a minute before each meeting. A click joins it
- The Dock icon shows how many chats are unread

## Calendar and meetings

Your meetings for the next two weeks by day, the one on now marked. *Join* opens the
meeting straight in Teams on the web, and a click on a meeting opens its chat. The
meeting on now, or next today, also sits in the top bar with *Join*.

Calls themselves still open in Teams.

## People and status

- **Your status:** available, busy, do not disturb, be right back, appear away or appear
  offline, from the menu under your picture
- **Everyone's status:** a dot on the avatar of everyone you chat with shows theirs,
  out of office too
- **Your status message,** from the same menu: cleared after an hour, four hours, today,
  this week, or never
- **Your out of office:** Outlook's automatic replies, which Teams shows too. On now, or
  between two days picked from a calendar, with a reply inside your organisation and
  one outside it (to your contacts or everyone). Work and school accounts only
- **What others say of themselves:** a one-to-one chat shows the other person's status
  message under their name, or that they're out of office and until when, with the
  start of their automatic reply in a strip under the header. Hover either for all of it
- **Profiles:** click someone's name or picture (in a message, the people panel, or a
  one-on-one chat's header) for their card: title and department, how they show and
  what they're doing, their status message, out of office and until when (with their
  automatic reply), email, phone, office and manager, and a chat or call with them

## Saved and reminders

- **Saved messages:** *Save message* in a message's menu. The *Saved* chip in the list
  shows them, the latest saved first, and a click opens each where it was written. Kept
  on this computer
- **Remind me** of a message from its right-click menu: in 20 minutes, an hour, three
  hours, tomorrow morning, next Monday, or a day and time you pick. When it comes due a
  notification opens the message. One due while drift was closed comes when it next
  starts

## Light on the machine

A single native process: no browser engine, no helper processes, no idle CPU. The
window only redraws when something on it changes, and drift keeps a fraction of the
memory the official app does.

It talks to the same services the Teams web app uses: the chat service for
conversations and messages, the chat aggregator for teams, channels and chats, the
middle tier for people's names, and Microsoft Graph for out of office. These services are
not a documented public API, so they may change.

**Updates itself** from the GitHub releases: it checks now and then, downloads a new
version in the background (checked against the release's SHA-256 sums) and offers
*Restart to update* in the top bar. Quitting installs it too. Turn it off under your
picture (*Update automatically*), or update from a terminal with `drift update`.

## Settings

Settings (⌘,) has:

- **Appearance:** three dark themes (Midnight, Dim, Slate) and two light ones (Paper,
  Cool), or follow the system. Seven accent colours. Text from 90 to 125% (⌘+ ⌘−)
- **Layout:** which tabs the top bar shows, a compact list with or without message
  previews, link previews, and the browser links open with
- **Notifications:** sound, message text, posts in followed channels, quiet hours and
  keywords
- **Composer:** Enter or ⌘Enter to send, formatting hints and bar, emoticons to emoji
- **Updates:** updating automatically
- **Help:** the shortcuts, the log

### Where drift keeps things

- **Settings:** `~/Library/Application Support/drift/` (macOS), `%APPDATA%\drift\`
  (Windows) or `~/.config/drift/` (Linux)
- **The sign-in:** in the system keychain, never in a file
- **The log:** `~/Library/Logs/drift/drift.log` (macOS), `%LOCALAPPDATA%\drift\drift.log`
  (Windows) or `~/.local/state/drift/drift.log` (Linux)

## Privacy

drift talks to Microsoft's Teams services and Microsoft Graph with your own sign-in, and
to GitHub to look for updates. It has no server of its own, no telemetry and no account
with us.

Link previews read public https pages straight from your computer, never ones on your
own network. Turn them off in Settings → Layout.

## Shortcuts

⌘ on a Mac, Ctrl elsewhere. ⌘/ shows them in drift too.

| Keys | |
|---|---|
| ⌘K | Search |
| ⌘N | New chat |
| ⌘W | Close the tab |
| Ctrl+Tab | Next tab |
| ⌘[ ⌘] | Back, forward (or the mouse's buttons) |
| ⌘T | Go to a conversation |
| ⌘\\ | The list, or its pictures only |
| ⌘⇧\\ | Hide or show the list |
| ⌘1 – ⌘4 | Activity, Chats, Teams, Calendar |
| ⌥↑ ⌥↓ | Previous or next conversation |
| ⌥⇧↑ ⌥⇧↓ | Previous or next unread one |
| ⌘⇧U | Mark the conversation unread |
| ⌘F | Find in the conversation |
| Enter (or ⌘Enter) | Send |
| Shift+Enter (or Enter) | New line |
| ↑ | Edit your last message (in an empty box) |
| Esc | Cancel a quote or an edit |
| Tab | Move between controls and messages |
| R, E, Delete | On a message: quote, edit, delete |
| Shift+F10 | On a message: its menu |
| ⌘B ⌘I ⌘⇧X | Bold, italic, strikethrough while typing |
| ⌘+ ⌘− ⌘0 | Bigger, smaller, usual size |
| ⌘R | Refresh |
| ⌘/ | These shortcuts |
| ⌘, | Settings |
