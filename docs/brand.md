# Brand and visual identity

This guide defines how every Kemloop product looks and sounds: the Android and Windows app, the website and any new screen. Black background (white in light mode), orange `#FF4500` for actions, light blue `#4CC9F0` for information, bold titles, short texts. The base is the look of the project's website, [kooment.com](https://kooment.com).

Files: the logos and the machine-readable values are in [`brand/`](../brand/). If this page and [`brand/tokens.json`](../brand/tokens.json) differ, fix both in the same pull request.

## 1. Principles

- **Black first, and an equal light mode.** The background is pure black, or pure white in light mode; cards are only slightly different.
- **Orange acts, light blue informs.** Orange marks the main action or what is active. Light blue marks links, people and what is verified. Neither is decoration.
- **Clear for anyone.** Large text, common words, one step per screen.
- **No mascot.** The symbol, the color and the typeface identify the brand.

## 2. Name and logo

There is one name for people, on the app and on the website: **Kemloop**. The website is kemloop.com, in [`site/`](../site/).

| File | Use |
|---|---|
| [`symbol.svg`](../brand/symbol.svg) | Symbol in orange: the default |
| [`symbol-white.svg`](../brand/symbol-white.svg), [`symbol-black.svg`](../brand/symbol-black.svg) | One-color printing, engraving, Android monochrome icon |
| [`kemloop-on-dark.svg`](../brand/kemloop-on-dark.svg), [`kemloop-on-light.svg`](../brand/kemloop-on-light.svg) | Symbol and name |
| [`app-icon.svg`](../brand/app-icon.svg) | App icon: orange symbol on black, on Android's 108-unit adaptive canvas and inside its 66-unit safe zone |

- In the logo the name is lowercase (kemloop). In a sentence, write Kemloop.
- Clear space: at least a quarter of the symbol's height on every side.
- Minimum height: 16 px for the symbol alone, 20 px with the name.
- Do not rotate it, add gradients or shadows, change the orange or add characters.

## 3. Colors

Every product has two modes with the same tokens. Black is the face of the brand: covers, icons and store images use the dark mode.

| Token | Dark | Light | Use |
|---|---|---|---|
| `background` | `#000000` | `#FFFFFF` | Background of every screen |
| `surface` | `#0E0E10` | `#F6F6F7` | Cards, panels, bars |
| `surfaceRaised` | `#1A1A1D` | `#ECECEE` | Secondary buttons, fields, received messages |
| `accent` | `#FF4500` | `#FF4500` | Main action, symbol |
| `accentText` | `#FF4500` | `#C23400` | Orange text and small icons, such as the active tab |
| `accentContainer` | `#331306` | `#FFE3D8` | Sent messages, selected option |
| `info` | `#4CC9F0` | `#006C8C` | Second accent: links, contacts' initials, verified, the field being edited |
| `infoContainer` | `#06242E` | `#D9F2FB` | Background behind `info` |
| `text` | `#FFFFFF` | `#0E0E10` | Titles and main text |
| `textSoft` | `#E4E4E7` | `#2A2A2E` | Long text |
| `textMuted` | `#9A9AA0` | `#5C5C62` | Dates, help, details |
| `textDisabled` | `#6E6E73` | `#8E8E94` | Disabled items only |
| `border` / `borderStrong` | white at 10 % / 15 % | black at 10 % / 15 % | Cards / buttons and fields |
| `success` | `#34D399` | `#0B7A4F` | Delivered, node on |
| `warning` | `#FBBF24` | `#8A5A00` | Offline, waiting |
| `error` | `#FF6B8A` | `#C2214A` | Something failed, destructive action |

On paper and in documents, use the light column.

Rules:

- **White text on orange only when large**: 19 px bold or more. Its contrast is 3.4:1, enough for large text (3:1) and not for small text (4.5:1, [WCAG 2.2](https://www.w3.org/TR/WCAG22/#contrast-minimum)).
- **Small text on orange, such as a counter, is black** (6.1:1).
- **`info` is never a button background.** It reads well at any size (10.9:1 on black, 6:1 on white), but the action is always orange.
- **Color is never the only sign of a state.** Add an icon and a word.
- **One orange action per screen.** The others are gray buttons (`surfaceRaised`).
- **QR codes are black on white**, so that any camera reads them.
- **Light and dark have the same rank.** An app follows the device, and lets the user choose one in Settings. Check every new screen in both.
- **Do not reuse a dark value in light mode.** The dark green, yellow and pink do not reach 3:1 on white.

## 4. Typography

[Plus Jakarta Sans](https://github.com/tokotype/PlusJakartaSans) for everything, and IBM Plex Mono for technical data such as versions and addresses. Both use the SIL Open Font License 1.1.

| Style | Size (px) | Weight | Line height | Letter spacing |
|---|---|---|---|---|
| `display` (website front page) | 48 | 800 | 1.08 | -0.025 em |
| `title` (screen title) | 28 | 800 | 1.2 | -0.025 em |
| `heading` | 20 | 700 | 1.3 | -0.02 em |
| `button` | 19 | 700 | 1.25 | 0 |
| `body` (text and messages) | 16 | 400 | 1.5 | 0 |
| `label` | 14 | 600 | 1.4 | 0 |
| `caption` (the smallest) | 12 | 400 | 1.4 | 0 |

- A title may have one word in orange.
- Apps bundle the font files with their license. They never download fonts at run time, which would tell a third party that the app was opened.
- Sizes follow the user's text size setting; no screen may cut text.

## 5. Shapes and components

Flat: layers are separated by tone and thin borders, without shadows or gradients.

- Corners: 16 px cards, 18 px messages (6 px where they join others), 12 px buttons, 8 px fields.
- Spacing: 4, 8, 12, 16, 24, 32, 48 px. Minimum touch target: 48 px.
- Icons: see section 6.

| Component | Appearance |
|---|---|
| Main button | `accent` background, white `button` text |
| Secondary button | `surfaceRaised` background, `borderStrong`, `text` |
| Two buttons together | Same width and height, side by side, centered under what they act on. Where the texts do not fit, one below the other, still the same width (`ButtonPair` in the app). Send and Receive always share the whole width of their card |
| Download button (website) | Main or secondary button with the icon of the system above its name; version and size below, in IBM Plex Mono, `textMuted` |
| Destructive button | `surfaceRaised` background, `error` text and border; asks for confirmation |
| Sent message | `accentContainer`, on the right, `text` |
| Received message | `surfaceRaised`, on the left, `text` |
| Writing a message | One box: `surface`, `borderStrong`, 24 px corners; text on top, actions of 40 px below, only send in `accent` |
| Voice note | Play, the volume in bars (`textMuted`; what was heard, `accentText` if sent and `info` if received), duration |
| Unread counter | `accent` background, black number |
| Notice above the content (`Notice` in the app) | `surface` card with `border`; icon on `accentContainer`; a `body` title in bold and one short line in `textMuted`. An arrow opens the details. Buttons of the same size, `accentText` on `accentContainer` for the one that accepts, so that the screen keeps a single full orange action. What a person must know before accepting, such as who sees what, is always in the line, never only in the details |
| Node status | Colored dot, a word (On, Connecting, Off) and one line that explains it |

## 6. Icons

[Lucide](https://lucide.dev) outline icons: 24-unit grid, 2 px stroke, rounded ends. The set in [`brand/icons/`](../brand/icons/) covers the current screens (Lucide 1.96.0; ISC license, some icons MIT; keep [`LICENSE`](../brand/icons/LICENSE) with the files). One meaning, one icon, on every product:

| Meaning | Icon | Meaning | Icon |
|---|---|---|---|
| Chats | `messages-square` | Sent | `check` |
| Sent message, in the activity | `send` | Delivered | `check-check` |
| Add contact | `user-plus` | Waiting | `clock` |
| Contact | `user` | Warning | `triangle-alert` |
| My code | `qr-code` | Error | `circle-x` |
| Share | `share-2` | Verified | `shield-check` |
| Copy | `copy` | Recover account | `key-round` |
| Search | `search` | Private | `lock` |
| My node | `server` | Delete | `trash-2` |
| Turn on or off | `power` | Download | `download` |
| Online | `wifi` | Settings | `settings` |
| Offline | `wifi-off` | About | `info` |
| Back | `arrow-left` | Paste | `clipboard-paste` |
| Several people | `users` | Remove contact | `user-minus` |
| Edit | `pencil` | Connecting | `refresh-cw` |
| Network | `network` | Phone | `smartphone` |
| Photo | `image` | File | `file` |
| Close | `x` | | |
| Computer | `laptop` | Connected devices | `monitor-smartphone` |
| Space used | `hard-drive` | On since | `calendar-clock` |
| Advanced options | `sliders-horizontal` | Wallet | `wallet` |
| Rewards | `coins` | New wallet, more | `plus` |
| Paid | `arrow-up-right` | Received | `arrow-down-left` |
| Test coins from the chain | `gift` | Test chain | `boxes` |
| Less | `minus` | Change wallet | `arrow-left-right` |
| Scan a code | `scan-qr-code` | Block | `ban` |
| Notifications | `bell` | More options | `ellipsis-vertical` |
| Send a message | `arrow-up` | Record a voice note | `mic` |
| More or fewer details | `chevron-down` | Play, pause | `play`, `pause` |

- Size: 24 px; 20 px next to text; 32 px on an empty screen. The touch target stays at 48 px.
- Color: `text`, or `textMuted` when inactive. `accent` only for the active item, `info` for verified. State colors only for states.
- Put a word next to the icon. An icon alone is fine for send, back, search and more options, with a label for screen readers.
- Need another one? Take it from Lucide and add it here. Do not mix icon families or use emoji as icons.

## 7. Images

| File | Use |
|---|---|
| [`cover-kemloop`](../brand/images/cover-kemloop.png) | Preview when a link is shared, 1200 × 630 px |
| [`github-social`](../brand/images/github-social.png) | Preview of the GitHub repository, 1280 × 640 px |
| [`play-feature-graphic`](../brand/images/play-feature-graphic.png) | Google Play header, 1024 × 500 px |
| [`app-icon-512`](../brand/images/app-icon-512.png) | Google Play icon and avatar of the GitHub organization, 512 × 512 px |
| [`background`](../brand/images/background.svg) | Background for front pages and presentations |

The covers and the header also have an SVG source next to the PNG.

- The brand graphic is the symbol, very large and cropped, in `surfaceRaised` on black. No other illustrations are needed.
- Screenshots are real, in dark mode (add a light one when showing that mode) and with invented names and messages. Never show a real person's chat, address or code.
- Photos, if any, show everyday people and phones, in natural light. No padlocks, hooded hackers, green code or coins.
- Every image has alternative text.

## 8. Voice

Friendly and direct; in Spanish, address the user as "tú". Use words that someone without technical knowledge understands.

| Instead of | Write |
|---|---|
| Peer connection error | Offline. It will be sent on its own. |
| Generate key pair | Create my account |
| Node active, 3 peers | Your node is on |

- A button says what will happen: "Share link", not "OK".
- An error says what happened and what to do.
- Technical names go in "About" or in the website's footer.
- Never promise what does not exist. While it is a test version, say so.

## 9. How to use it

**In a new screen:** `background` behind everything; one `title`; content in `surface` cards; one orange button; everything else secondary. Then check: does the text fit with the largest text size, does each state have an icon and a word, is there only one orange action, does it read well in light and in dark mode?

**On the website:** load both fonts from the site itself, copy the values of `tokens.json` into CSS variables (light and dark, following the system), and set `cover-kemloop.png` as the sharing image.

**In a document or on paper:** white background, black text, the `-on-light` logo and `accentText` of the light mode for orange text.

| Do | Do not |
|---|---|
| Logo on black or white, with clear space | Rotate, recolor or stretch it |
| One orange action per screen | Orange on every button |
| Black small text on orange | White small text on orange |
| State with icon and word | A colored dot alone |
| Flat tones | Orange backgrounds or gradients |

## 10. Flutter mapping

The app's theme is [`app/lib/theme.dart`](../app/lib/theme.dart) (Material 3): `brandTheme(BrandColors.light)` and `brandTheme(BrandColors.dark)`, with the roles set by hand. A test compares the colors with `tokens.json` and checks the contrast of text in both modes. Take colors from `Theme.of(context)`, and icons from [`app/lib/brand_icons.dart`](../app/lib/brand_icons.dart). Do not use `colorSchemeSeed`: it generates other tones.

| `ColorScheme` role | Token |
|---|---|
| `surface` | `background` |
| `surfaceContainerLow`, `surfaceContainer` | `surface` |
| `surfaceContainerHigh`, `surfaceContainerHighest` | `surfaceRaised` |
| `primary` / `onPrimary` | `accent` / white (large text only) |
| `primaryContainer` / `onPrimaryContainer` | `accentContainer` / `text` |
| `secondaryContainer` / `onSecondaryContainer` | `accentContainer` / `text` |
| `tertiary` / `onTertiary` | `info` / `background` |
| `tertiaryContainer` / `onTertiaryContainer` | `infoContainer` / `info` |
| `secondary` / `onSecondary` | `surfaceRaised` / `text` |
| `onSurface` / `onSurfaceVariant` | `text` / `textMuted` |
| `outlineVariant` / `outline` | `border` / `borderStrong` |
| `error` / `onError` | `error` / `background` |

`success` and `warning` have no Material role: use `BrandColors.of(context)`, never `BrandColors.dark` or `BrandColors.light` in a widget. In the text theme, `headlineMedium` is `title`, `titleLarge` is `heading` (also the title of a top bar), `bodyLarge` is `body`, `labelLarge` is `label`, `bodySmall` is `caption`, and `bodyMedium` is secondary text at 14 px, weight 400.

## 11. Current state (2026-12-26)

The app follows this guide from the version after 0.3.0. The website (`site/`) follows it, in light and dark mode according to the device.
