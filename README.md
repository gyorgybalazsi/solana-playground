# Solana Playground: on-chain guestbook

An [Anchor](https://www.anchor-lang.com/) program where anyone can create a guestbook and anyone can sign it. Every signature is its own account on Solana.

## How it works

| Instruction | Who signs | What it does |
|---|---|---|
| `create_guestbook(title)` | the owner | Creates the owner's guestbook (one per wallet). |
| `sign_guestbook(name, message)` | anyone | Adds an entry. The signer pays the rent for it. |
| `delete_entry()` | the entry's author, or the guestbook owner | Closes the entry and refunds its rent to the author. |

Accounts (all PDAs of the program):

| Account | Seeds | Holds |
|---|---|---|
| `Guestbook` | `["guestbook", owner]` | owner, title, `entry_count`, `active_entries`, created_at |
| `Entry` | `["entry", guestbook, index as u64 LE]` | guestbook, author, index, name, message, created_at |

Design notes:

- **One account per entry.** Entries don't share a growing account, so there is no size cap on a guestbook and each signer pays only for their own entry.
- **Predictable addresses.** `entry_count` is the index of the next entry, so a client can derive every entry address from the guestbook alone (indexes `0..entry_count`, skipping any that were deleted). Deleted indexes are never reused.
- **Moderation without theft.** The owner can delete spam, but the rent always goes back to the entry's author (`has_one = author` plus `close = author`).
- **Validation.** Title is 1 to 64 bytes, name 1 to 32 bytes, message 1 to 280 bytes, all after trimming whitespace.
- **Events.** `GuestbookCreated`, `GuestbookSigned` and `EntryDeleted` are emitted for indexers and UIs.

## Layout

```
programs/guestbook/src/
  lib.rs                 program entry points
  state.rs               Guestbook and Entry accounts
  constants.rs           seeds and length limits
  error.rs               custom errors
  events.rs              emitted events
  instructions/          one file per instruction
programs/guestbook/tests/guestbook.rs   LiteSVM integration tests
```

## Build and test

Needs the Solana CLI (Agave 3.x) and Anchor CLI 1.x, or the `solanafoundation/anchor:v1.0.2` Docker image, which has both.

```sh
anchor keys sync   # put your local program keypair's address into lib.rs and Anchor.toml
anchor build       # builds target/deploy/guestbook.so and the IDL in target/idl/
cargo test         # runs the LiteSVM tests against the built .so
```

The tests run in-process with [LiteSVM](https://github.com/LiteSVM/litesvm), so no local validator is needed. They cover creating, signing, input limits, index ordering, deletion by the author and by the owner, rent refunds, and that strangers can neither delete entries nor redirect the refund.

## Deploy to devnet

```sh
solana config set --url devnet
solana airdrop 2
anchor deploy --provider.cluster devnet
```

The program can also be pasted into [Solana Playground](https://beta.solpg.io) as a single Anchor project if you prefer to build and deploy from the browser.
