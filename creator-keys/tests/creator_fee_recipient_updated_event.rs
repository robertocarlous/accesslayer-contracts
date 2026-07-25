//! Integration test verifying structured log event for creator fee recipient
//! update (#607).
//!
//! Event shape emitted by `update_creator_fee_recipient`:
//! - topics: `(CREATOR_FEE_RECIPIENT_UPDATED_EVENT_NAME, creator)`
//! - data:   `CreatorFeeRecipientUpdatedEvent { creator_id, old_recipient, new_recipient, updated_at_ledger }`

mod contract_test_env;

use contract_test_env::{register_creator_keys, register_test_creator, test_env_with_auths};
use creator_keys::events;
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, IntoVal,
};

#[test]
fn test_creator_fee_recipient_updated_event_emitted_with_correct_fields() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_test_creator(&env, &client, "alice");
    let new_recipient = Address::generate(&env);

    // Initial fee recipient defaults to the creator themselves.
    let old_recipient = client.get_creator_fee_recipient(&creator);

    client.update_creator_fee_recipient(&creator, &new_recipient);

    let event_log = env.events().all();
    assert!(!event_log.is_empty(), "an event must be emitted");

    let (_, topics, data) = event_log.last().unwrap();

    // Topic is distinct from the protocol fee recipient event.
    let event_name: soroban_sdk::Symbol = topics.get(0).unwrap().into_val(&env);
    assert_eq!(event_name, events::CREATOR_FEE_RECIPIENT_UPDATED_EVENT_NAME);
    assert_ne!(
        event_name,
        events::PROTOCOL_FEE_RECIPIENT_UPDATED_EVENT_NAME,
        "creator fee recipient event topic must differ from the protocol fee recipient event"
    );

    let emitted_event: events::CreatorFeeRecipientUpdatedEvent = data.into_val(&env);
    assert_eq!(emitted_event.creator_id, creator);
    assert_eq!(emitted_event.old_recipient, old_recipient);
    assert_eq!(emitted_event.new_recipient, new_recipient);
    assert_eq!(emitted_event.updated_at_ledger, env.ledger().sequence());
}
