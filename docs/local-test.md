# Local test: two phones and nodes on your own computer

Try Kemloop's chat without any server: a Windows computer runs three mailbox nodes, and two Android phones on the same Wi-Fi use them. It costs nothing, and messages do not leave your network.

> **There is a quicker way.** Since version 0.3.0 the desktop app has its own node, and phones find it by themselves: press **Turn on my node** ([ADR 0012](adr/0012-node-in-the-app.md)). This guide is for watching what several nodes do.

> **Test version, not audited.** Do not send anything important.

## What you need

- A computer with Windows 10 or 11 (64-bit), on during the test.
- Two phones with Android 8.0 or later, or one phone and the Kemloop app for Windows on the computer. All devices on the same Wi-Fi. Guest networks often keep devices apart, so use the main one.

## Steps

1. On GitHub, open **Actions → ci**, choose the latest successful run on `main`, and download the artifact **`kemloop-local-nodes-windows`** (you must be signed in to GitHub). It holds the nodes and the script.
2. Extract the whole ZIP file to a folder and double-click **`start-local-nodes.cmd`**. If Windows warns that it does not know the file, choose **More info → Run anyway**: test builds are not signed.
3. Windows asks once for permission to change the firewall. Answer **Yes**: it lets devices on your local network, and no others, reach the nodes.
4. The window shows an address such as `http://192.168.1.20:8080`. Open it in the browser of each phone and follow the page: download the app from kemloop.com and install it, copy the node addresses, and paste them in **Settings › Network**. To use the Windows app as one of the two, do the same on the computer.
5. In each app, share **Settings › My code** with the other phone, add the other as a contact, and write.

A new chat needs the other phone to have been online once with the nodes set: that is when it publishes the keys others use to reach it.

## Reading the window

The window shows what each node does as it happens. Nodes only see encrypted fragments, and the log holds no contents, accounts or packet ids.

| Request | What is happening |
|---|---|
| `publish-prekeys` | A phone came online and left one-time keys for others to write to it |
| `take-prekeys` | A phone is about to write to someone and takes one of their keys |
| `store` | A piece of an encrypted message arrives |
| `notify` | The recipient's inbox gets the receipt of a message |
| `inbox` | A phone checks for new messages (every 15 seconds while the app is open) |
| `list`, `fetch` | The recipient downloads the pieces |
| `collected` | The recipient has the message, and the node deletes its pieces |

The same lines are kept in `data\node1\node.log` and so on, until the next start.

## If something fails

| Problem | What to check |
|---|---|
| Android refuses to install the app over an earlier one | An earlier CI debug build is signed with another key: uninstall it first (this deletes its account) |
| The phone cannot open the page | Same Wi-Fi on both, mobile data and VPN off on the phone, no guest network. If you refused the firewall permission, start again and answer Yes |
| The script picks the wrong network (VPN, virtual machine) | Run `.\start-local-nodes.cmd -Address 192.168.1.20` with the computer's Wi-Fi address |
| The app says it is not connected after the computer restarts | The router may have given the computer another address: open the page again and copy the new addresses |
| Port in use | `-BasePort 4200` for the nodes, `-PagePort 8090` for the page |
| The app says the contact cannot receive messages right now | Open the app on the other phone once with the nodes set, then try again |
| Requests refused as too old | Set date and time to automatic on both phones |

## Stop and clean up

Press Ctrl+C in the window to stop the nodes. Messages not collected yet stay in `data\` and are there on the next start, until they expire (72 hours). To remove the firewall rules, run `.\start-local-nodes.cmd -RemoveFirewall`, then delete the folder.

## More computers, or no Windows

Nodes on several devices form one network. On another computer, start a node by hand and give it an address of the first one:

```sh
cargo run --release -p mailbox-node -- --data-dir ./node4 \
    --listen /ip4/<this computer's address>/udp/4104/quic-v1 \
    --bootstrap /ip4/192.168.1.20/udp/4101/quic-v1/p2p/12D3Koo…
```

Add the address it prints to **Settings › Network** in the app. Listen on the real network address, not on `0.0.0.0`, so that the printed address is one the phones can use.

## How it is checked

`scripts/local-nodes/check.sh` starts the nodes with the script, reads their addresses from the page, and sends a file between two accounts. CI runs it on Windows (job "Local nodes on Windows") before it publishes the ZIP file. Phones are not part of the automatic check.

## Limits

This tests the app and the mailbox protocol, not how nodes behave across the internet (addresses behind routers, distance, load). For that, use the published app ([pending tests](../gitbook/project/help-test.md)).
