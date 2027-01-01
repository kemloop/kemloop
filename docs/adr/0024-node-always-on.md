# ADR 0024: The node stays on if the user chooses it

Status: **accepted** (2027-01-01). The maintainers proposed the design, and the project lead approved it.

## Context

The node runs inside the Windows app ([ADR 0012](0012-node-in-the-app.md)). Since [ADR 0019](0019-message-notifications.md) it goes on when the window closes, but only with notifications on. Two things still turned it off without anyone deciding it: restarting the computer, until the user opened Kemloop, and the computer going to sleep by itself. Today there are very few nodes, and while none answers nobody can send or receive.

A node that is always on uses power and data, so it must be the user's choice, and easy to undo.

## Decision

1. **Two switches in "My node", both off at first:** "Open with Windows" and "Keep the computer awake".
2. **Open with Windows** adds the app to the programs that Windows starts when the user signs in (the `Run` key of the current user, without administrator rights). It starts with `--background`: next to the clock, without a window. While this is on, closing the window leaves the app there, also with notifications off.
3. **Windows is where that choice is kept**, not the app's preferences. Who turns it off in the Task Manager or in Windows Settings sees it off in the app too. Uninstalling removes it.
4. **Keep the computer awake** asks Windows not to go to sleep by itself (`PowerSetRequest`, system only). It applies while the node is on **and the computer is plugged in**, so it does not drain a battery. The screen turns off as usual.
5. **The app does not change the computer's power settings.** Closing the lid, the power button and "Sleep" work as before. Windows ends the request when the user does any of that, and the app makes it again when the computer wakes up.
6. **The node, the connection and the notifications no longer wait for a screen to be drawn.** Flutter may draw none while the window is hidden.

## Alternatives considered

- **On by default, or together with the node.** More nodes, but it would use people's power without asking.
- **A Windows service.** It would run before anyone signs in. It needs administrator rights and another program with access to the account's folder. It can come later if nodes need it.
- **A scheduled task that wakes the computer.** It surprises people, and a laptop in a bag would turn on.
- **Changing what the lid does.** It is a setting of the whole computer, and a closed laptop may get too hot.

## Consequences

- After a restart, also one by Windows Update, the node comes back **when the user signs in**, not before.
- On battery, or with the lid closed, the computer sleeps and the node stops. Waiting messages stay on the disk until they expire.
- A computer that stays awake uses more power. How much has not been measured.
- Only Windows, the only computer with a published app.

## How it is checked

- `app/windows/test/always_on_test.cpp`, in CI on Windows: both choices against the real registry and power requests, also when the Task Manager turns the first one off.
- `app-release.yml`, on Windows: the installed app starts as at sign-in, shows no window, turns its node on and keeps the computer awake (`powercfg /requests`); opening it shows the window, closing it hides it; uninstalling removes it from the programs that start with Windows.
- `app/test/always_on_test.dart`: the switches, and the node and the notifications without a screen.
- Not tried yet: a real restart, and a real computer left alone for hours.
