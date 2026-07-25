//! Integration test for issue #606: admin update of protocol fee bps takes
//! effect on the very next buy, without requiring reinitialization.
//!
//! Scope:
//! - Initialize the contract with a protocol fee bps of 200.
//! - Perform one buy and record the protocol fee charged.
//! - Admin updates protocol fee bps to 400 (no reinitialization).
//! - Perform a second buy at the same supply step (a fresh creator's first
//!   buy, so both buys price at supply 0) and record the protocol fee charged.
//! - Assert the second fee is exactly double the first.

mod contract_test_env;

use contract_test_env::{
    compute_expected_protocol_fee, register_creator_keys, register_test_creator,
    set_pricing_and_fees, test_env_with_auths,
};
use soroban_sdk::testutils::Address as _;

const KEY_PRICE: i128 = 1000;
const INITIAL_PROTOCOL_BPS: u32 = 200;
const UPDATED_PROTOCOL_BPS: u32 = 400;
const BPS_MAX: u32 = 10_000;

#[test]
fn test_protocol_fee_bps_update_applies_to_next_buy_without_reinitialization() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);

    // Initialize with protocol fee bps of 200.
    let admin = set_pricing_and_fees(
        &env,
        &client,
        KEY_PRICE,
        BPS_MAX - INITIAL_PROTOCOL_BPS,
        INITIAL_PROTOCOL_BPS,
    );
    let protocol_recipient = soroban_sdk::Address::generate(&env);
    client.set_protocol_fee_recipient(&admin, &protocol_recipient);

    assert_eq!(client.get_protocol_fee_bps(), INITIAL_PROTOCOL_BPS);

    // First buy: a fresh creator's first purchase, priced at supply step 0.
    let creator_a = register_test_creator(&env, &client, "alice");
    let buyer_a = soroban_sdk::Address::generate(&env);

    let balance_before_first = client.get_protocol_recipient_balance();
    client.buy_key(&creator_a, &buyer_a, &KEY_PRICE, &None);
    let balance_after_first = client.get_protocol_recipient_balance();
    let first_fee = balance_after_first - balance_before_first;

    let expected_first_fee = compute_expected_protocol_fee(KEY_PRICE, INITIAL_PROTOCOL_BPS);
    assert_eq!(
        first_fee, expected_first_fee,
        "first buy must use the 200 bps fee rate"
    );

    // Admin updates the protocol fee bps mid-sequence; no reinitialization call.
    client.set_fee_config(
        &admin,
        &(BPS_MAX - UPDATED_PROTOCOL_BPS),
        &UPDATED_PROTOCOL_BPS,
    );
    assert_eq!(client.get_protocol_fee_bps(), UPDATED_PROTOCOL_BPS);

    // Second buy: a different creator's first purchase, so it prices at the
    // same supply step (0) as the first buy, isolating the bps change as the
    // only variable affecting the fee.
    let creator_b = register_test_creator(&env, &client, "bob");
    let buyer_b = soroban_sdk::Address::generate(&env);

    let balance_before_second = client.get_protocol_recipient_balance();
    client.buy_key(&creator_b, &buyer_b, &KEY_PRICE, &None);
    let balance_after_second = client.get_protocol_recipient_balance();
    let second_fee = balance_after_second - balance_before_second;

    let expected_second_fee = compute_expected_protocol_fee(KEY_PRICE, UPDATED_PROTOCOL_BPS);
    assert_eq!(
        second_fee, expected_second_fee,
        "second buy must use the 400 bps fee rate after the admin update"
    );

    assert_eq!(
        second_fee,
        first_fee * 2,
        "fee difference between buys must be exactly 2x, reflecting the doubled bps"
    );
}
