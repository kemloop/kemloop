# ADR 0019: The device itself looks for new messages, without a push service

Status: **accepted** (2027-01-01). The maintainers proposed the design, and the project lead chose the fast way as the default on Android.

## Context

The app read messages only while it was on screen (#101). Phones stop apps that are not being used, and the usual way around is a push service: the sender's server tells Google or Apple, and they wake the app. That company then learns which device receives messages and when, and Kemloop would need servers of its own to talk to it.

Computers are simpler: an app may go on without a window. But closing Kemloop's window ended it, and the node with it.

## Decision

1. **No push service.** The device asks its nodes, as it does with the app open, and makes the notification itself. Nobody new learns anything, and nothing changes in the protocol.
2. **The notification says only how many messages there are**, not who wrote nor what. Other apps, watches and computers linked to the phone can read notifications, and some makers copy them to their services.
3. **Nothing runs until the user says so.** A card above the chats asks once; Settings changes it.
4. **On Android there are two ways**, and the first one is what "Turn on" chooses:
   - **Fast.** A foreground service (`WatchService`, type `remoteMessaging`) looks every 2 minutes, and when the connection comes back. Android requires a fixed notification while it runs. The app asks to be left out of battery limits, because otherwise Android keeps it off the network while the phone sleeps. When it cannot connect it waits longer each time, up to 15 minutes.
   - **Now and then.** A periodic job of Android, at most every 15 minutes, without a fixed notification. While the phone is not used, Android may delay it for hours. It also runs next to the service, to start it again if Android ended it.
5. **Flutter does not run in the background.** The service calls the Rust library directly (`app/rust/src/background.rs`), in the same process as the app if it is open, so both share the connection and the locks. While the app is on screen, only the app reads.
6. **On Windows, closing the window leaves the app next to the clock**, with its node working. The icon's menu closes it completely. Starting Kemloop again shows the window that already exists. Windows shows the notifications of that icon; no package is needed.
7. A check also sends what waited, including the two checks that tell the sender that the message arrived.
8. **A device that looks by itself does not take the account back.** After a recovery on another device ([ADR 0020](0020-account-backup-in-the-app.md)), the earlier one may still be on, with the same identity key. If it published new one-time keys, contacts would take them and their messages would not reach the device in use. So, without the user, a device publishes keys only if it was the one recovered, or if it has seen no message for keys of another device and the keys on the nodes stay low for a minute (`crates/client-core/src/other_device.rs`). With the app open nothing changes.

## Alternatives considered

- **Google's push service (FCM).** The fastest and the one that uses least battery. Google would learn when each device gets messages, phones without Google would be left out, and the project would need a server with Google's credentials, which every node would have to notify.
- **UnifiedPush.** Open, but the user has to install another app, and its server learns when messages arrive. It may be added later as an option.
- **A connection that stays open**, with the node telling the device at once. Faster than asking every 2 minutes, and possibly lighter on the battery. It needs a change in the protocol, and connections through the bridge send traffic to stay open. Worth measuring later.
- **Showing who wrote.** More useful at a glance, and what other messengers do by default. It could be an option once the app can be locked (#107).

## Consequences

- A phone with the app closed tells about a message in about 2 minutes; asleep, Android may space the checks out to some 9 minutes or more. **The battery it uses has not been measured on real phones.**
- Some makers end apps in the background whatever Android's rules say. The job helps, but a user of such a phone may have to allow Kemloop in the maker's own settings.
- The nodes and the bridge see the device ask at regular times during the whole day, not only while the app is open.
- Google Play asks to justify two permissions: the foreground service, and leaving the battery limits, which it accepts for messaging apps that cannot use its push service ([Android documentation](https://developer.android.com/training/monitoring-device-state/doze-standby)).
- Windows does not start Kemloop when the computer starts, unless the user chooses it ([ADR 0024](0024-node-always-on.md)). After a restart, notifications and the node come back when the user opens the app.
- After a recovery, the earlier device still shows the messages that were written for its own keys. If the user opens the app on it, it publishes keys again. Only revoking a device (phase 3) ends that.
- iPhone does not allow any of this. It will need its own decision.

## How it is checked

- `app/rust/tests/own_node.rs`: a check without a connection connects, counts each message once, and acknowledges it only to people the user added or wrote to. Messages of someone blocked (ADR 0021) are not announced.
- `app/rust/tests/recovery.rs`: the lost phone goes on looking by itself during and after the recovery, and every message reaches the recovered one.
- `scripts/check-android-notifications.sh`, in CI: an emulator where the app was never opened tells about a message with the job, with the service, and with the phone asleep, and the notification does not hold the text.
- `app-release.yml`, on Windows: the window closes and the app goes on, a second start shows it again, and an update replaces it while it is hidden.
