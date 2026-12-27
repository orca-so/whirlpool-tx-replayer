use crate::{
    account_data_store::AccountDataStore,
    replay_engine::ReplayEngine,
    types::Slot,
};

use super::{
    create_engine, deserialize_whirlpool, ix, replay, WHIRLPOOL_PROGRAM_FOR_TESTING,
};

fn clone_accounts(src: &AccountDataStore) -> AccountDataStore {
    let mut dst = AccountDataStore::new_on_memory();
    src.traverse(|pubkey, data| {
        dst.upsert(pubkey, data)?;
        Ok(())
    })
    .unwrap();
    dst
}

fn engine_from_accounts(accounts: AccountDataStore) -> ReplayEngine {
    ReplayEngine::new(
        Slot::new(1, 1, 1),
        WHIRLPOOL_PROGRAM_FOR_TESTING.to_vec(),
        accounts,
    )
}

#[test]
fn test_initialize_pool_v2_loads_token_badge_after_environment_rebuild() {
    let mut engine = create_engine();

    let initialize_config = ix(
        "initializeConfig",
        r#"{"dataDefaultProtocolFeeRate": 300, "dataFeeAuthority": "3Q4pMMf5e2wcqYMGZhjpDWEmWaAVAVzMxKJtsv2iMu1R", "dataCollectProtocolFeesAuthority": "EXz6jkK22aa6jqgkG4q3GXm5Ankb6gh8Dsk4VytWupf7", "dataRewardEmissionsSuperAuthority": "34H4AgZt4CpS4488bWNcXUZFqpbXrfCnS7ika2BUwY3p", "keyWhirlpoolsConfig": "Drks8NktGoBWtV5YPWwKEWR9skUWypjmS6q46ckjPi8D", "keyFunder": "GwH3Hiv5mACLX3ufTw1pFsrhSPon5tdw252DBs4Rx4PV", "keySystemProgram": "11111111111111111111111111111111"}"#,
    );
    let initialize_config_extension = ix(
        "initializeConfigExtension",
        r#"{"keyWhirlpoolsConfig": "Drks8NktGoBWtV5YPWwKEWR9skUWypjmS6q46ckjPi8D", "keyWhirlpoolsConfigExtension": "wZi7YVspjM6XstrUPdk7o3mGNhakt8GgLMfcn5HWYXi", "keyFunder": "r21Gamwd9DtyjHeGywsneoQYR39C1VDwrw7tWxHAwh6", "keyFeeAuthority": "3Q4pMMf5e2wcqYMGZhjpDWEmWaAVAVzMxKJtsv2iMu1R", "keySystemProgram": "11111111111111111111111111111111"}"#,
    );
    let set_config_feature_flag = ix(
        "setConfigFeatureFlag",
        r#"{"dataFeatureFlag": {"name":"tokenBadge","enabled":true}, "keyWhirlpoolsConfig": "Drks8NktGoBWtV5YPWwKEWR9skUWypjmS6q46ckjPi8D", "keyAuthority": "GwH3Hiv5mACLX3ufTw1pFsrhSPon5tdw252DBs4Rx4PV"}"#,
    );
    let initialize_fee_tier = ix(
        "initializeFeeTier",
        r#"{"dataTickSpacing": 64, "dataDefaultFeeRate": 3000, "keyWhirlpoolsConfig": "Drks8NktGoBWtV5YPWwKEWR9skUWypjmS6q46ckjPi8D", "keyFeeTier": "C7HVbbKnAnuXfhZ87mefqWPXDo2cjrj35yYmq3HhV1D6", "keyFunder": "r21Gamwd9DtyjHeGywsneoQYR39C1VDwrw7tWxHAwh6", "keyFeeAuthority": "3Q4pMMf5e2wcqYMGZhjpDWEmWaAVAVzMxKJtsv2iMu1R", "keySystemProgram": "11111111111111111111111111111111"}"#,
    );
    let initialize_token_badge_a = ix(
        "initializeTokenBadge",
        r#"{"keyWhirlpoolsConfig": "Drks8NktGoBWtV5YPWwKEWR9skUWypjmS6q46ckjPi8D", "keyWhirlpoolsConfigExtension": "wZi7YVspjM6XstrUPdk7o3mGNhakt8GgLMfcn5HWYXi", "keyTokenBadgeAuthority": "3Q4pMMf5e2wcqYMGZhjpDWEmWaAVAVzMxKJtsv2iMu1R", "keyTokenMint": "7Xws5FruPQGB3Jq9xj4Cc55rruVjY8mdzmmr6wpUHeqB", "keyTokenBadge": "FpegWLV3Gj8ye8gP9Jc5VPWXm6q4cWCSHoc6g56KYEyv", "keyFunder": "r21Gamwd9DtyjHeGywsneoQYR39C1VDwrw7tWxHAwh6", "keySystemProgram": "11111111111111111111111111111111"}"#,
    );
    let set_token_badge_attribute_a = ix(
        "setTokenBadgeAttribute",
        r#"{"dataAttribute": {"name":"requireNonTransferablePosition","required":true}, "keyWhirlpoolsConfig": "Drks8NktGoBWtV5YPWwKEWR9skUWypjmS6q46ckjPi8D", "keyWhirlpoolsConfigExtension": "wZi7YVspjM6XstrUPdk7o3mGNhakt8GgLMfcn5HWYXi", "keyTokenBadgeAuthority": "3Q4pMMf5e2wcqYMGZhjpDWEmWaAVAVzMxKJtsv2iMu1R", "keyTokenMint": "7Xws5FruPQGB3Jq9xj4Cc55rruVjY8mdzmmr6wpUHeqB", "keyTokenBadge": "FpegWLV3Gj8ye8gP9Jc5VPWXm6q4cWCSHoc6g56KYEyv"}"#,
    );
    let initialize_pool_v2 = ix(
        "initializePoolV2",
        r#"{"dataTickSpacing": 64, "dataInitialSqrtPrice": "92233720368547758080", "keyWhirlpoolsConfig": "Drks8NktGoBWtV5YPWwKEWR9skUWypjmS6q46ckjPi8D", "keyTokenMintA": "7Xws5FruPQGB3Jq9xj4Cc55rruVjY8mdzmmr6wpUHeqB", "keyTokenMintB": "7j8yxRszXTonjCS7LsnvLtitRSBCggPM2Bx9yzJjcT9y", "keyTokenBadgeA": "FpegWLV3Gj8ye8gP9Jc5VPWXm6q4cWCSHoc6g56KYEyv", "keyTokenBadgeB": "AKC42rsBPMDu2F4DfSjzj3SeB2CGMEdbhVTDVJjrxM9N", "keyFunder": "r21Gamwd9DtyjHeGywsneoQYR39C1VDwrw7tWxHAwh6", "keyWhirlpool": "BsGwEuUqbfeUSDN4mmxhcGFhNYKypKH8NZjoQ7DQrFfC", "keyTokenVaultA": "FNiNQiXYgFhKcKuU16DuNDxZynVAmNG2DVs3ukXe1JeB", "keyTokenVaultB": "6tMEfTsiby8m1jh861Zb23aTQt65c8mjVvL6PgkjXmjh", "keyFeeTier": "C7HVbbKnAnuXfhZ87mefqWPXDo2cjrj35yYmq3HhV1D6", "keyTokenProgramA": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", "keyTokenProgramB": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", "keySystemProgram": "11111111111111111111111111111111", "keyRent": "SysvarRent111111111111111111111111111111111", "decimalsTokenMintA": 0, "decimalsTokenMintB": 0}"#,
    );

    replay(&mut engine, &initialize_config);
    replay(&mut engine, &initialize_config_extension);
    replay(&mut engine, &set_config_feature_flag);
    replay(&mut engine, &initialize_fee_tier);
    replay(&mut engine, &initialize_token_badge_a);
    replay(&mut engine, &set_token_badge_attribute_a);

    // Start a fresh Bank from the store so the badge exists only in AccountDataStore.
    // A same-Bank replay would still see the badge left by initializeTokenBadge.
    let mut rebuilt = engine_from_accounts(clone_accounts(engine.get_accounts()));
    replay(&mut rebuilt, &initialize_pool_v2);

    let whirlpool = deserialize_whirlpool(&rebuilt, "BsGwEuUqbfeUSDN4mmxhcGFhNYKypKH8NZjoQ7DQrFfC");
    assert!(whirlpool.is_non_transferable_position_required());
}
