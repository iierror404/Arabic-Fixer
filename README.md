# Arabic Fixer

A packet mod for **Cinnabar** that fixes Arabic chat text. Bedrock sends chat as logical-order UTF-8, but the client renders it left-to-right with no contextual shaping — so Arabic arrives reversed and with disconnected letters. Arabic Fixer rewrites chat packets in both directions, replacing Arabic runs with pre-shaped presentation forms in visual order.

## Features

- **Incoming chat** — other players' Arabic messages render connected and correctly ordered
- **Outgoing chat** — your own messages are pre-shaped before sending, so they display correctly for *every* client, modded or not
- **Contextual shaping** — isolated / initial / medial / final letter forms chosen per joining context, driven by Unicode joining-type data
- **Ligatures** — lam-alef, teh-jeem and ~160 other two-character ligatures
- **Safe passthrough** — `§` formatting codes, Latin text, names, numbers, commands (`/...`), and all non-chat packets are left untouched
- **Both `TextData` layouts** — `MessageOnly` and `AuthorAndMessage` chat packets, plus `filtered_message` when present

## Installation

1. Import `arabic-fix.wasm` through the Cinnabar **Mods** library.
2. Approve the **`packets`** permission when prompted — this is a trusted grant that lets the mod see and rewrite session traffic.

> Only one packet mod can be active per session. If another mod already holds the `packets` grant, disable it first.

## Usage

No configuration, no keybinds — it works automatically on every chat message in both directions.

## How it works

- `on-batch` inspects each relayed batch for `Text` packets (id 9) and decodes only the string fields it needs.
- Arabic runs (U+0600–U+06FF, U+0750–U+077F, U+0870–U+089F, U+08A0–U+08FF) are split into base+mark clusters, shaped using tables generated from `UnicodeData.txt` and `DerivedJoiningType.txt`, ligated, then emitted in visual order.
- Everything outside the message strings is copied byte-for-byte; batches with no Arabic pass through unchanged.

## Building

Requires the [Cinnabar](https://github.com/cinnabar-mc/cinnabar) workspace (`mod-api` path dependency):

```sh
cargo build -p arabic-fix-mod --target wasm32-unknown-unknown --release
pack-tool target/wasm32-unknown-unknown/release/arabic_fix_mod.wasm arabic-fix.wasm \
    --grants grants.json --name "Arabic Fix" --version 0.1.0 \
    --description "..." --authors iierror404
```

## Project layout

```
src/
  lib.rs      packet-mod entry point (start / on_batch / tick / stop)
  packet.rs   Bedrock batch + Text packet codec and rewrite logic
  shaping.rs  Unicode joining tables and the shaping engine
```

## Known limitations

- Zero-width joiners/non-joiners and explicit bidi control characters currently break shaping runs.
- Coverage focuses on the main Arabic blocks; some extended presentation forms are not mapped.
- Digits inside Arabic text are kept in logical order as a unit rather than fully bidi-resolved.

## License

Source provided as-is for use with Cinnabar.
