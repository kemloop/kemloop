---
description: "Try Kemloop payments and node rewards with test coins that have no value: turn on the test chain, make wallets, pay and earn with your node."
---

# Try payments and rewards

From version 0.8.2, Kemloop has wallets and node rewards to try out, with test coins called TKEM. In 0.8.0 and 0.8.1 making a wallet fails: [update the app](../get-started/install-kemloop.md#update-to-a-newer-version) first.

{% hint style="danger" %}
**Test coins have no value.** They cannot be bought or sold, and they will not turn into anything else. Anyone offering to sell you some is trying to deceive you.
{% endhint %}

## Turn on the test chain

Payments are written on a chain, and one Windows computer has to keep it. On a phone you only use it.

{% stepper %}
{% step %}
### Turn on your node

On the computer, open **My node** and [turn it on](../run-a-node/turn-on-my-node.md). Your phone reaches the chain through it.
{% endstep %}

{% step %}
### Turn on the chain

In the same tab, open **Test chain** and choose **Turn on the test chain**. It takes a few seconds, and from then on it starts with the app.
{% endstep %}
{% endstepper %}

Payments work while that computer is on, with Kemloop open. Coins and wallets are kept when it is off.

## Make a wallet and pay

1. Open the **Wallet** tab and choose **Create a wallet**. It is separate from your chat account.
2. Choose **Get 100 test coins**. The button appears while the wallet has less than 10.
3. To be paid, choose **Receive** and show the code or share the address. From the version after 0.9.0, **Send in a chat** writes it to a contact.
4. To pay, choose **Send**, write the wallet to pay and the amount. On Android, the button next to the wallet scans the other person's code. On Windows, paste the address.

Tap the name of the wallet to change to another one, or to make a new one.

### Pay from a chat

When someone sends you the address of their wallet in a message, **Send TKEM** appears below it. Choose it, write the amount and confirm. If you have no wallet yet, the app makes one.

{% hint style="warning" %}
The address of a chat account looks like the address of a wallet, and coins sent to one are lost. The app refuses your own account and those of your contacts, but it cannot recognize the account of someone you have not added.
{% endhint %}

### Name other people's wallets

Tap a payment and write a name for the other wallet. From then on you see it in your payments, and you can choose it in **Send**. Only you see the names: they stay on your device and, if you include your wallets, in your [account backup](protect-your-account.md#make-a-backup).

{% hint style="info" %}
**Payments are public**: which wallet paid which, when and how much. [kemloop.com/scan](https://kemloop.com/scan) shows those of the project's test chain. They never say who or where you are. If you move coins between your own wallets, anyone can see that they are related.
{% endhint %}

If you delete the app's data, its wallets are lost, unless they are in your [account backup](protect-your-account.md#make-a-backup).

## Earn with your node

On the computer, open **My node** and choose **Collect in my wallet**. While the node is on, it is counted once every 5 minutes, and the reward arrives when that time ends.

The reward goes up when the network needs more nodes than there are, and down when there are plenty. To see it, open **Test chain** and raise **Nodes the network needs**. In a real network this would be measured, and it would change once a day.

## See the errors

**Test chain** lists what went wrong, such as a payment that was not accepted. The list has no wallets or amounts, and it stays on your computer. Copy it if you want to send it to someone who can help.

## If something fails

| The app says | What to do |
|---|---|
| "The test chain does not answer." | On the computer that keeps it, check that Kemloop is open and that the node and the test chain are on |
| "A different test chain answers." | Choose **Use the new chain** to start there. What you had stays on the earlier one |
| "It was sent, but the chain has not confirmed it." | Look at your payments in a minute before sending it again |
