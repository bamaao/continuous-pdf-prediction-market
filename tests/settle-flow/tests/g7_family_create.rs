//! TC-TRD-FR-002 and TC-TRD-IF-002 on a BanksClient ledger.
//! The reviewer signs `create_gaussian_market`. The account id is
//! `ids::interval`, because the instruction rejects a raw 32-byte `0x03` id.
//! Load this with a `genesis-open` market `.so` (`SBF_OUT_DIR`).

use anchor_lang::AccountDeserialize;
use math::prior::truncated_normal;
use math::Q64;
use solana_program_test::{ProgramTest, ProgramTestContext};
use solana_sdk::clock::Clock;
use solana_sdk::instruction::Instruction;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::transaction::Transaction;
use solana_system_interface::instruction as system_instruction;

const CLOSE_TS: i64 = 1_900_000_000;
const N: u16 = 32;

fn q(n: i64) -> i128 {
    Q64::from_int(n).raw()
}

async fn start() -> ProgramTestContext {
    let mut pt = ProgramTest::default();
    pt.set_compute_max_units(1_400_000);
    pt.add_program("market", market::ID, None);
    pt.add_program("risk", risk::ID, None);
    let mut ctx = pt.start_with_context().await;
    set_time(&mut ctx, CLOSE_TS - 86_400).await;
    ctx
}

async fn set_time(ctx: &mut ProgramTestContext, ts: i64) {
    let mut clock: Clock = ctx.banks_client.get_sysvar().await.unwrap();
    clock.unix_timestamp = ts;
    ctx.set_sysvar(&clock);
}

async fn send(ctx: &mut ProgramTestContext, ixs: Vec<Instruction>, extra: &[&Keypair]) {
    let payer = ctx.payer.insecure_clone();
    let blockhash = ctx.banks_client.get_latest_blockhash().await.unwrap();
    let mut signers: Vec<&Keypair> = vec![&payer];
    signers.extend_from_slice(extra);
    let tx = Transaction::new_signed_with_payer(&ixs, Some(&payer.pubkey()), &signers, blockhash);
    ctx.banks_client.process_transaction(tx).await.unwrap();
}

async fn send_err(ctx: &mut ProgramTestContext, ixs: Vec<Instruction>, extra: &[&Keypair]) -> String {
    let payer = ctx.payer.insecure_clone();
    let blockhash = ctx.banks_client.get_latest_blockhash().await.unwrap();
    let mut signers: Vec<&Keypair> = vec![&payer];
    signers.extend_from_slice(extra);
    let tx = Transaction::new_signed_with_payer(&ixs, Some(&payer.pubkey()), &signers, blockhash);
    format!("{:?}", ctx.banks_client.process_transaction(tx).await.unwrap_err())
}

fn air(to: Pubkey, lamports: u64, payer: Pubkey) -> Instruction {
    system_instruction::transfer(&payer, &to, lamports)
}

fn interval_args(
    reviewer: Pubkey,
    id_hash: [u8; 32],
    topic: [u8; 32],
    tag: [u8; 32],
) -> market::state::IntervalArgs {
    market::state::IntervalArgs {
        common: market::state::CreateCommon {
            id_hash,
            n: N,
            close_ts: CLOSE_TS,
            risk_lock_ts: CLOSE_TS,
            beta: q(100),
            c_m: 0,
            fee_bps: 999,
            fee_timing: 1,
            authorized_reporter: Pubkey::default(),
            report_window_secs: 1,
            challenge_secs: 1,
            n_layers: 1,
            d_unit: 10_000,
            gamma_bps: 0,
            alpha_r_bps: 1,
            platform: reviewer,
            report_open_ts: CLOSE_TS,
            committee_bond: 9,
        },
        topic,
        tag,
        x_min: q(0),
        x_max: q(i64::from(N)),
        mu: q(i64::from(N) / 2),
        sigma: q(2),
    }
}

#[tokio::test]
async fn g7_tc_trd_fr_002_and_if_002_reviewer_signs_family_create() {
    let mut ctx = start().await;
    let reviewer = Keypair::new();
    let payer = ctx.payer.pubkey();
    send(
        &mut ctx,
        vec![air(reviewer.pubkey(), 10_000_000_000, payer)],
        &[],
    )
    .await;
    send(
        &mut ctx,
        vec![client::init_protocol(
            reviewer.pubkey(),
            market::state::ProtocolArgs {
                platform: reviewer.pubkey(),
                fee_bps: 30,
                fee_timing: 0,
                report_window_secs: 400,
                challenge_secs: 400,
                committee_bond: 1,
                tap_cap_max: 1,
                alpha_r_bps: 7_000,
                keeper: reviewer.pubkey(),
            },
        )],
        &[&reviewer],
    )
    .await;

    let topic = [0x11; 32];
    let tag = [0x22; 32];
    let id_hash = market::ids::interval(market::state::Family::Gaussian as u8, &topic, &tag);
    assert_ne!(id_hash, [0x03; 32]);
    let args = interval_args(reviewer.pubkey(), id_hash, topic, tag);
    let market_key = client::market_pda(&id_hash);
    send(
        &mut ctx,
        vec![
            client::create_gaussian(reviewer.pubkey(), id_hash, N, args.clone()),
            client::risk_open_book(reviewer.pubkey(), market_key),
        ],
        &[&reviewer],
    )
    .await;

    let market_acc = ctx
        .banks_client
        .get_account(market_key)
        .await
        .unwrap()
        .expect("market account");
    let mut market_data: &[u8] = &market_acc.data;
    let market = market::state::Market::try_deserialize(&mut market_data).unwrap();
    assert_eq!(market.id_hash, id_hash);
    assert_eq!(market.family, market::state::Family::Gaussian as u8);
    assert_eq!(market.status, market::state::Status::Trading as u8);
    assert_eq!(market.creator, reviewer.pubkey());
    assert_eq!(market.close_ts, CLOSE_TS);
    assert_eq!(market.fee_bps, 30);
    assert_ne!(market.fee_bps, args.common.fee_bps);
    assert_eq!(market.platform, reviewer.pubkey());
    assert_eq!(market.committee_bond, 1);
    assert_ne!(market.committee_bond, args.common.committee_bond);
    for name in ["approved", "rejected", "pending_review", "duplicate"] {
        assert!(
            !market_acc.data.windows(name.len()).any(|w| w == name.as_bytes()),
            "{name} is on the market account"
        );
    }

    let grid_key = client::grid_pda(&market_key);
    let grid_acc = ctx
        .banks_client
        .get_account(grid_key)
        .await
        .unwrap()
        .expect("grid account");
    let mut grid_data: &[u8] = &grid_acc.data;
    let grid = market::state::Grid::try_deserialize(&mut grid_data).unwrap();
    assert_eq!(grid.market, market_key);
    let prior = truncated_normal(
        N as usize,
        Q64::from_raw(args.x_min),
        Q64::from_raw(args.x_max),
        Q64::from_raw(args.mu),
        Q64::from_raw(args.sigma),
    );
    let shard = market::state::Grid::shard_len(N, 0) as usize;
    let written: Vec<i128> = prior.iter().take(shard).map(|v| v.raw()).collect();
    assert_eq!(grid.p0, written);
    assert!(prior.iter().any(|v| v.raw() != 0));

    let book = client::risk_book(&market_key);
    assert!(ctx.banks_client.get_account(book).await.unwrap().is_some());

    let raw_id = [0x03; 32];
    let raw_args = interval_args(reviewer.pubkey(), raw_id, [0x03; 32], [0x03; 32]);
    let refused = send_err(
        &mut ctx,
        vec![client::create_gaussian(reviewer.pubkey(), raw_id, N, raw_args)],
        &[&reviewer],
    )
    .await;
    assert!(
        refused.contains("IdMismatch") || refused.contains("locked identity") || refused.contains("6000"),
        "raw 0x03 id must be refused, got {refused}"
    );
    let raw_market = client::market_pda(&raw_id);
    assert!(ctx.banks_client.get_account(raw_market).await.unwrap().is_none());

    set_time(&mut ctx, CLOSE_TS).await;
    let late_topic = [0x33; 32];
    let late_id = market::ids::interval(market::state::Family::Gaussian as u8, &late_topic, &tag);
    let late_args = interval_args(reviewer.pubkey(), late_id, late_topic, tag);
    let late = send_err(
        &mut ctx,
        vec![client::create_gaussian(reviewer.pubkey(), late_id, N, late_args)],
        &[&reviewer],
    )
    .await;
    assert!(
        late.contains("BadClock") || late.contains("6007"),
        "create at close must fail, got {late}"
    );
    assert!(ctx
        .banks_client
        .get_account(client::market_pda(&late_id))
        .await
        .unwrap()
        .is_none());
}
