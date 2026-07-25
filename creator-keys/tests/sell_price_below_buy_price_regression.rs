//! Integration test confirming sell price is strictly less than the preceding
//! buy price at the same supply step (#603).
//!
//! A buy at supply `s` moves supply to `s + 1` and is priced at `s`, while a
//! sell at supply `s` moves supply to `s - 1` and is priced at `s - 1`. Since
//! the curve price is monotonically increasing with supply under a positive
//! slope, the sell price must always be strictly less than the buy price
//! observed at the same supply step.

mod contract_test_env;

use contract_test_env::{
    compute_expected_bonding_curve_price, register_creator_keys, register_test_creator,
    set_curve_slope, set_pricing_and_fees, test_env_with_auths,
};
use soroban_sdk::{testutils::Address as _, Address};

const KEY_PRICE: i128 = 1_000;
const CREATOR_BPS: u32 = 9_000;
const PROTOCOL_BPS: u32 = 1_000;
const CURVE_SLOPE: i128 = 25;

/// Advances supply to `target` by buying keys with `buyer`, fetching a fresh
/// buy quote before each purchase so it works correctly under bonding-curve
/// pricing (where the price changes with each buy).
fn advance_supply_to(
    client: &creator_keys::CreatorKeysContractClient<'_>,
    creator: &Address,
    buyer: &Address,
    target: u32,
) {
    let current = client.get_total_key_supply(creator);
    for _ in current..target {
        let quote = client.get_buy_quote(creator);
        client.buy_key(creator, buyer, &quote.total_amount, &None);
    }
}

/// At supply step `step`, asserts the sell price (priced at `step - 1`) is
/// strictly less than the buy price (priced at `step`), and that both match
/// the bonding curve formula and its spread.
fn assert_sell_below_buy_at_step(
    client: &creator_keys::CreatorKeysContractClient<'_>,
    creator: &Address,
    buyer: &Address,
    step: u32,
) {
    advance_supply_to(client, creator, buyer, step);
    assert_eq!(client.get_total_key_supply(creator), step);

    let buy_price = client.get_buy_quote(creator).price;
    let sell_price = client.get_sell_quote(creator, buyer).price;

    assert!(
        sell_price < buy_price,
        "sell price ({sell_price}) must be strictly less than buy price ({buy_price}) at supply step {step}"
    );

    let expected_buy_price = compute_expected_bonding_curve_price(CURVE_SLOPE, KEY_PRICE, step);
    let expected_sell_price =
        compute_expected_bonding_curve_price(CURVE_SLOPE, KEY_PRICE, step - 1);
    assert_eq!(
        buy_price, expected_buy_price,
        "buy price must match the bonding curve formula at supply step {step}"
    );
    assert_eq!(
        sell_price, expected_sell_price,
        "sell price must match the bonding curve formula at supply step {step}"
    );

    let expected_spread = expected_buy_price - expected_sell_price;
    assert_eq!(
        buy_price - sell_price,
        expected_spread,
        "buy/sell spread must match the bonding curve formula at supply step {step}"
    );
}

#[test]
fn test_sell_price_strictly_below_buy_price_at_supply_steps_1_5_10() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    set_pricing_and_fees(&env, &client, KEY_PRICE, CREATOR_BPS, PROTOCOL_BPS);
    set_curve_slope(&env, &client, CURVE_SLOPE);
    let creator = register_test_creator(&env, &client, "alice");
    let buyer = Address::generate(&env);

    for step in [1u32, 5, 10] {
        assert_sell_below_buy_at_step(&client, &creator, &buyer, step);
    }
}
