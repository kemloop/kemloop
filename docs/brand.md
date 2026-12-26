# Brand and visual identity

This guide defines how every Kemloop product looks and sounds: the Android and Windows app, the website and any new screen. Black background, one accent color (orange `#FF4500`), bold white titles, short texts. The base is the look of [kooment.com](https://kooment.com).

Files: the logos and the machine-readable values are in [`brand/`](../brand/). If this page and [`brand/tokens.json`](../brand/tokens.json) differ, fix both in the same pull request.

## 1. Principles

- **Black first.** The background is pure black; cards are only slightly lighter.
- **Orange has a meaning.** It marks the main action or what is active. It is never decoration.
- **Clear for anyone.** Large text, common words, one step per screen.
- **No mascot.** The symbol, the color and the typeface identify the brand.

## 2. Name and logo

The same symbol identifies the Kemloop app and kooment.com.

| File | Use |
|---|---|
| [`symbol.svg`](../brand/symbol.svg) | Symbol in orange: the default |
| [`symbol-white.svg`](../brand/symbol-white.svg), [`symbol-black.svg`](../brand/symbol-black.svg) | One-color printing, engraving, Android monochrome icon |
| [`kemloop-on-dark.svg`](../brand/kemloop-on-dark.svg), [`kemloop-on-light.svg`](../brand/kemloop-on-light.svg) | Symbol and name of the app |
| [`kooment-on-dark.svg`](../brand/kooment-on-dark.svg), [`kooment-on-light.svg`](../brand/kooment-on-light.svg) | Symbol and name of the website |
| [`app-icon.svg`](../brand/app-icon.svg) | App icon: orange symbol on black, on Android's 108-unit adaptive canvas and inside its 66-unit safe zone |

- In the logo the name is lowercase (kemloop). In a sentence, write Kemloop.
- Clear space: at least a quarter of the symbol's height on every side.
- Minimum height: 16 px for the symbol alone, 20 px with the name.
- Do not rotate it, add gradients or shadows, change the orange or add characters.

## 3. Colors

| Token | Value | Use |
|---|---|---|
| `background` | `#000000` | Background of every screen |
| `surface` | `#0E0E10` | Cards, panels, bars |
| `surfaceRaised` | `#1A1A1D` | Secondary buttons, fields, received messages |
| `accent` | `#FF4500` | Main action, active item, links, symbol |
| `accentContainer` | `#331306` | Sent messages, selected option |
| `accentOnLight` | `#C23400` | Orange text on white: paper and documents |
| `text` | `#FFFFFF` | Titles and main text |
| `textSoft` | `#E4E4E7` | Long text |
| `textMuted` | `#9A9AA0` | Dates, help, details |
| `textDisabled` | `#6E6E73` | Disabled items only: 3.8:1 on `surface` |
| `border` / `borderStrong` | white at 10 % / 15 % | Cards / buttons and fields |
| `success` | `#34D399` | Delivered, node on |
| `warning` | `#FBBF24` | Offline, waiting |
| `error` | `#FF6B8A` | Something failed, destructive action |

Rules:

- **White text on orange only when large**: 19 px bold or more. Its contrast is 3.4:1, enough for large text (3:1) and not for small text (4.5:1, [WCAG 2.2](https://www.w3.org/TR/WCAG22/#contrast-minimum)).
- **Small text on orange, such as a counter, is black** (6.1:1).
- **Color is never the only sign of a state.** Add an icon and a word.
- **One orange action per screen.** The others are dark buttons.
- **QR codes are black on white**, so that any camera reads them.
- **Apps are always dark**, also when the system uses light mode.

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

- Corners: 16 px cards and messages, 12 px buttons, 8 px fields.
- Spacing: 4, 8, 12, 16, 24, 32, 48 px. Minimum touch target: 48 px.
- Icons: outline, 2 px stroke, rounded ends, like [Lucide](https://lucide.dev).

| Component | Appearance |
|---|---|
| Main button | `accent` background, white `button` text |
| Secondary button | `surfaceRaised` background, `borderStrong`, white text |
| Destructive button | `surfaceRaised` background, `error` text and border; asks for confirmation |
| Sent message | `accentContainer`, on the right, white text |
| Received message | `surfaceRaised`, on the left, white text |
| Unread counter | `accent` background, black number |
| Node status | Colored dot, a word (On, Connecting, Off) and one line that explains it |

## 6. Voice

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

## 7. Flutter mapping

For the app's `ThemeData` (Material 3, `Brightness.dark`), set the roles by hand. Do not use `colorSchemeSeed`: it generates other tones.

| `ColorScheme` role | Token |
|---|---|
| `surface` | `background` |
| `surfaceContainerLow`, `surfaceContainer` | `surface` |
| `surfaceContainerHigh`, `surfaceContainerHighest` | `surfaceRaised` |
| `primary` / `onPrimary` | `accent` / `text` (large text only) |
| `primaryContainer` / `onPrimaryContainer` | `accentContainer` / `text` |
| `secondary` / `onSecondary` | `surfaceRaised` / `text` |
| `onSurface` / `onSurfaceVariant` | `text` / `textMuted` |
| `outlineVariant` / `outline` | `border` / `borderStrong` |
| `error` / `onError` | `error` / `#000000` |

`success` and `warning` have no Material role: use a `ThemeExtension`. Set the badge theme to `accent` with black text.

## 8. Current state (2026-12-26)

| Element | kooment.com | App 0.2.0 |
|---|---|---|
| Colors | Follows the guide | Teal `#1B6E6A`: replace |
| Icon and logo | Follows the guide | Placeholder icon: replace |
| Typeface | Follows the guide; technical data still shows the system's monospace font | System font: bundle both fonts |
| Appearance | Dark | Follows the system: make it always dark |
| Sizes | Some text at 10 and 11 px and buttons at 16 px: raise to 12 and 19 px | Buttons to 19 px |

**[O]** Whether both names, Kemloop and kooment, stay in the long term. The guide holds either way, because the symbol is shared.
