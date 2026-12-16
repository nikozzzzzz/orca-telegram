# Orca Telegram Delivery

Send text or one document from a local agent to a fixed private Telegram chat.
The Rust binary runs on demand behind OpenSSH in a Linux container. It accepts
a single JSON header terminated by LF, followed by raw file bytes. It never
accepts a destination or a server-side file path from the client.

## Server

1. Install Rust, Cargo, OpenSSH server, CA certificates and curl. Run
   `cargo test && cargo build --release` and install the binary as
   `/usr/local/bin/orca-telegram`.
2. Create a dedicated unprivileged account with a login shell, locked password
   and a dedicated SSH key. Prefix the public key in authorized_keys with
   `restrict,command="/usr/bin/timeout 290 /usr/local/bin/orca-telegram" `.
   Disable other login methods for this account.
3. Create a bot with BotFather and start it in your private chat. Verify your
   own chat ID using getUpdates. Never bind automatically to the first sender.
4. Outside the checkout, create two root-owned curl configuration files
   readable only by root and the dedicated account group (0640).
   In `/etc/orca-telegram/message` use the following template, replacing both
   placeholders privately. In `/etc/orca-telegram/document` change sendMessage
   to sendDocument.

```
url = "https://api.telegram.org/bot<TOKEN>/sendMessage"
form-string = "chat_id=<CHAT_ID>"
```

## Client

Use Python 3 and OpenSSH. Put a dedicated SSH configuration at
`~/.orca-send/config` with a Host alias of `orca-send`, HostName, User,
IdentityFile, IdentitiesOnly yes, BatchMode yes, StrictHostKeyChecking yes
and a verified host key in known_hosts. Keep private keys outside this repo.

```sh
python send.py --text "Build complete"
python send.py --file ./release.apk --text "Android build"
```

A successful call prints the Telegram message ID. Check the chat after a
transport timeout before retrying. There is no queue or automatic retry.
Maximum file size is 50,000,000 bytes. Text and captions are limited to
4096 and 1024 UTF-16 units respectively. Files are buffered in memory.
The dedicated account can read the token. Protect the host, the account
and its backups. Only send artifacts explicitly requested by the owner.
