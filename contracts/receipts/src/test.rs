#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, BytesN, Env, String};

struct Fixture {
    env: Env,
    client: ReceiptsClient<'static>,
    admin: Address,
    attester: Address,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let attester = Address::generate(&env);
    let id = env.register(Receipts, (admin.clone(), attester.clone()));
    let client = ReceiptsClient::new(&env, &id);
    Fixture {
        env,
        client,
        admin,
        attester,
    }
}

fn domain(env: &Env) -> String {
    String::from_str(env, "anchor.example")
}

fn key(env: &Env, byte: u8) -> BytesN<32> {
    BytesN::from_array(env, &[byte; 32])
}

#[test]
fn constructor_sets_admin_and_attester() {
    let f = setup();
    assert_eq!(f.client.admin(), f.admin);
    assert_eq!(f.client.attester(), f.attester);
    assert_eq!(f.client.key_for(&domain(&f.env)), None);
}

#[test]
fn attester_binds_a_key_to_a_domain() {
    let f = setup();
    let d = domain(&f.env);
    let k = key(&f.env, 0x11);

    f.client.bind_key(&d, &k);

    assert_eq!(f.client.key_for(&d), Some(k));
}

#[test]
fn attester_rebinds_a_domain_to_a_new_key() {
    let f = setup();
    let d = domain(&f.env);
    let old = key(&f.env, 0x11);
    let new = key(&f.env, 0x22);

    f.client.bind_key(&d, &old);
    f.client.bind_key(&d, &new);

    assert_eq!(f.client.key_for(&d), Some(new));
}

#[test]
fn binding_one_domain_does_not_change_another() {
    let f = setup();
    let first = String::from_str(&f.env, "first.example");
    let second = String::from_str(&f.env, "second.example");
    let first_key = key(&f.env, 0x11);
    let second_key = key(&f.env, 0x22);

    f.client.bind_key(&first, &first_key);
    f.client.bind_key(&second, &second_key);

    assert_eq!(f.client.key_for(&first), Some(first_key));
    assert_eq!(f.client.key_for(&second), Some(second_key));
}

#[test]
fn a_bind_from_an_unauthorised_address_fails() {
    let f = setup();
    let d = domain(&f.env);
    let original = key(&f.env, 0x11);
    let replacement = key(&f.env, 0x22);
    f.client.bind_key(&d, &original);

    f.env.set_auths(&[]);
    let res = f.client.try_bind_key(&d, &replacement);

    assert!(
        matches!(res, Err(Err(_))),
        "an unauthorised bind must abort, got {res:?}"
    );
    assert_eq!(f.client.key_for(&d), Some(original));
}

#[test]
fn admin_can_rotate_the_attester() {
    let f = setup();
    let next = Address::generate(&f.env);

    f.client.set_attester(&next);

    assert_eq!(f.client.attester(), next);
    assert_eq!(f.client.admin(), f.admin);
}

#[test]
fn a_rotated_attester_can_bind_keys() {
    let f = setup();
    let next = Address::generate(&f.env);
    let d = domain(&f.env);
    let k = key(&f.env, 0x33);
    f.client.set_attester(&next);

    f.client.bind_key(&d, &k);

    assert_eq!(f.client.key_for(&d), Some(k));
}

#[test]
fn a_rotated_attester_replaces_the_stored_role() {
    let f = setup();
    let next = Address::generate(&f.env);
    f.client.set_attester(&next);

    assert_eq!(f.client.attester(), next);
    assert_ne!(f.client.attester(), f.attester);
}

#[test]
fn only_the_admin_can_rotate_the_attester() {
    let f = setup();
    let next = Address::generate(&f.env);

    f.env.set_auths(&[]);
    let res = f.client.try_set_attester(&next);

    assert!(
        matches!(res, Err(Err(_))),
        "an unauthorised rotation must abort, got {res:?}"
    );
    assert_eq!(f.client.attester(), f.attester);
}
