//! LiteSVM integration tests. Build the program first (`anchor build`), since
//! the tests load `target/deploy/guestbook.so`.

use {
    anchor_lang::{
        prelude::Pubkey, solana_program::instruction::Instruction, system_program,
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    guestbook::{Entry, Guestbook, ENTRY_SEED, GUESTBOOK_SEED},
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const LAMPORTS: u64 = 10_000_000_000;

struct Env {
    svm: LiteSVM,
}

impl Env {
    fn new() -> Self {
        let mut svm = LiteSVM::new();
        svm.add_program(
            guestbook::id(),
            include_bytes!("../../../target/deploy/guestbook.so"),
        )
        .unwrap();
        Self { svm }
    }

    fn wallet(&mut self) -> Keypair {
        let kp = Keypair::new();
        self.svm.airdrop(&kp.pubkey(), LAMPORTS).unwrap();
        kp
    }

    /// Sends one instruction. On failure returns the transaction logs.
    fn send(&mut self, ix: Instruction, payer: &Keypair) -> Result<(), Vec<String>> {
        self.svm.expire_blockhash();
        let msg =
            Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &self.svm.latest_blockhash());
        let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer]).unwrap();
        self.svm
            .send_transaction(tx)
            .map(|_| ())
            .map_err(|e| e.meta.logs)
    }

    fn account<T: AccountDeserialize>(&self, address: &Pubkey) -> Option<T> {
        let account = self.svm.get_account(address)?;
        if account.data.is_empty() {
            return None;
        }
        Some(T::try_deserialize(&mut account.data.as_slice()).unwrap())
    }

    fn lamports(&self, address: &Pubkey) -> u64 {
        self.svm.get_account(address).map_or(0, |a| a.lamports)
    }
}

fn guestbook_pda(owner: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[GUESTBOOK_SEED, owner.as_ref()], &guestbook::id()).0
}

fn entry_pda(guestbook: &Pubkey, index: u64) -> Pubkey {
    Pubkey::find_program_address(
        &[ENTRY_SEED, guestbook.as_ref(), &index.to_le_bytes()],
        &guestbook::id(),
    )
    .0
}

fn create_ix(owner: &Pubkey, title: &str) -> Instruction {
    Instruction::new_with_bytes(
        guestbook::id(),
        &guestbook::instruction::CreateGuestbook {
            title: title.to_string(),
        }
        .data(),
        guestbook::accounts::CreateGuestbook {
            owner: *owner,
            guestbook: guestbook_pda(owner),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn sign_ix(
    author: &Pubkey,
    guestbook: &Pubkey,
    index: u64,
    name: &str,
    message: &str,
) -> Instruction {
    Instruction::new_with_bytes(
        guestbook::id(),
        &guestbook::instruction::SignGuestbook {
            name: name.to_string(),
            message: message.to_string(),
        }
        .data(),
        guestbook::accounts::SignGuestbook {
            author: *author,
            guestbook: *guestbook,
            entry: entry_pda(guestbook, index),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn delete_ix(signer: &Pubkey, guestbook: &Pubkey, index: u64, author: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        guestbook::id(),
        &guestbook::instruction::DeleteEntry {}.data(),
        guestbook::accounts::DeleteEntry {
            signer: *signer,
            guestbook: *guestbook,
            entry: entry_pda(guestbook, index),
            author: *author,
        }
        .to_account_metas(None),
    )
}

fn assert_error(result: Result<(), Vec<String>>, code: &str) {
    let logs = result.expect_err("transaction should have failed");
    assert!(
        logs.iter().any(|l| l.contains(code)),
        "expected error {code}, logs were:\n{}",
        logs.join("\n")
    );
}

/// A world with one guestbook owned by `owner`.
fn setup() -> (Env, Keypair, Pubkey) {
    let mut env = Env::new();
    let owner = env.wallet();
    env.send(create_ix(&owner.pubkey(), "György's guestbook"), &owner)
        .unwrap();
    let gb = guestbook_pda(&owner.pubkey());
    (env, owner, gb)
}

#[test]
fn creates_a_guestbook() {
    let (env, owner, gb) = setup();
    let book: Guestbook = env.account(&gb).unwrap();
    assert_eq!(book.owner, owner.pubkey());
    assert_eq!(book.title, "György's guestbook");
    assert_eq!(book.entry_count, 0);
    assert_eq!(book.active_entries, 0);
}

#[test]
fn a_wallet_can_only_have_one_guestbook() {
    let (mut env, owner, _) = setup();
    assert!(env
        .send(create_ix(&owner.pubkey(), "Second"), &owner)
        .is_err());
}

#[test]
fn rejects_invalid_titles() {
    let mut env = Env::new();
    let owner = env.wallet();
    assert_error(
        env.send(create_ix(&owner.pubkey(), "   "), &owner),
        "InvalidTitle",
    );
    assert_error(
        env.send(create_ix(&owner.pubkey(), &"x".repeat(65)), &owner),
        "InvalidTitle",
    );
}

#[test]
fn anyone_can_sign_and_entries_are_indexed() {
    let (mut env, _owner, gb) = setup();
    let alice = env.wallet();
    let bob = env.wallet();

    env.send(sign_ix(&alice.pubkey(), &gb, 0, "Alice", "gm!"), &alice)
        .unwrap();
    env.send(
        sign_ix(&bob.pubkey(), &gb, 1, "  Bob  ", "  Hello from Bob  "),
        &bob,
    )
    .unwrap();

    let book: Guestbook = env.account(&gb).unwrap();
    assert_eq!(book.entry_count, 2);
    assert_eq!(book.active_entries, 2);

    let first: Entry = env.account(&entry_pda(&gb, 0)).unwrap();
    assert_eq!(first.author, alice.pubkey());
    assert_eq!(first.guestbook, gb);
    assert_eq!(first.index, 0);
    assert_eq!(first.name, "Alice");
    assert_eq!(first.message, "gm!");

    let second: Entry = env.account(&entry_pda(&gb, 1)).unwrap();
    assert_eq!(second.author, bob.pubkey());
    assert_eq!(second.index, 1);
    assert_eq!(second.name, "Bob", "name is trimmed");
    assert_eq!(second.message, "Hello from Bob", "message is trimmed");
}

#[test]
fn signing_requires_the_next_index() {
    let (mut env, _owner, gb) = setup();
    let alice = env.wallet();
    // Index 1 is not the next free slot (0 is), so the PDA seeds do not match.
    assert_error(
        env.send(
            sign_ix(&alice.pubkey(), &gb, 1, "Alice", "skip ahead"),
            &alice,
        ),
        "ConstraintSeeds",
    );
}

#[test]
fn rejects_invalid_names_and_messages() {
    let (mut env, _owner, gb) = setup();
    let alice = env.wallet();
    let a = alice.pubkey();
    assert_error(
        env.send(sign_ix(&a, &gb, 0, "", "hi"), &alice),
        "InvalidName",
    );
    assert_error(
        env.send(sign_ix(&a, &gb, 0, &"n".repeat(33), "hi"), &alice),
        "InvalidName",
    );
    assert_error(
        env.send(sign_ix(&a, &gb, 0, "Alice", " "), &alice),
        "InvalidMessage",
    );
    assert_error(
        env.send(sign_ix(&a, &gb, 0, "Alice", &"m".repeat(281)), &alice),
        "InvalidMessage",
    );
    // The limits themselves are accepted.
    env.send(
        sign_ix(&a, &gb, 0, &"n".repeat(32), &"m".repeat(280)),
        &alice,
    )
    .unwrap();
}

#[test]
fn author_can_delete_and_gets_rent_back() {
    let (mut env, _owner, gb) = setup();
    let alice = env.wallet();
    env.send(sign_ix(&alice.pubkey(), &gb, 0, "Alice", "oops"), &alice)
        .unwrap();
    let entry = entry_pda(&gb, 0);
    let rent = env.lamports(&entry);
    let before = env.lamports(&alice.pubkey());

    env.send(delete_ix(&alice.pubkey(), &gb, 0, &alice.pubkey()), &alice)
        .unwrap();

    assert!(env.account::<Entry>(&entry).is_none());
    // Alice paid the 5000-lamport fee and got the rent back.
    assert_eq!(env.lamports(&alice.pubkey()), before + rent - 5000);
    let book: Guestbook = env.account(&gb).unwrap();
    assert_eq!(book.entry_count, 1, "indexes are never reused");
    assert_eq!(book.active_entries, 0);

    // The next entry takes index 1, not the freed index 0.
    env.send(
        sign_ix(&alice.pubkey(), &gb, 1, "Alice", "take two"),
        &alice,
    )
    .unwrap();
}

#[test]
fn owner_can_moderate_and_rent_goes_to_author() {
    let (mut env, owner, gb) = setup();
    let spammer = env.wallet();
    env.send(
        sign_ix(&spammer.pubkey(), &gb, 0, "Spam", "buy now"),
        &spammer,
    )
    .unwrap();
    let rent = env.lamports(&entry_pda(&gb, 0));
    let before = env.lamports(&spammer.pubkey());

    env.send(
        delete_ix(&owner.pubkey(), &gb, 0, &spammer.pubkey()),
        &owner,
    )
    .unwrap();

    assert!(env.account::<Entry>(&entry_pda(&gb, 0)).is_none());
    assert_eq!(env.lamports(&spammer.pubkey()), before + rent);
}

#[test]
fn strangers_cannot_delete() {
    let (mut env, _owner, gb) = setup();
    let alice = env.wallet();
    let mallory = env.wallet();
    env.send(sign_ix(&alice.pubkey(), &gb, 0, "Alice", "hello"), &alice)
        .unwrap();

    assert_error(
        env.send(
            delete_ix(&mallory.pubkey(), &gb, 0, &alice.pubkey()),
            &mallory,
        ),
        "Unauthorized",
    );
    // Nor can they redirect the rent refund to themselves.
    assert_error(
        env.send(
            delete_ix(&mallory.pubkey(), &gb, 0, &mallory.pubkey()),
            &mallory,
        ),
        "ConstraintHasOne",
    );
    assert!(env.account::<Entry>(&entry_pda(&gb, 0)).is_some());
}
