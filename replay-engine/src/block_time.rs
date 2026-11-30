// Before Alpenglow, the block time recorded in a block is the same as the
// timestamp (Clock::unix_timestamp) observed by transactions in that block.
//
// After Alpenglow, the block time is updated after transaction execution.
// Therefore, transactions observe the block time recorded in the parent block,
// rather than the block time recorded in their own block.
//
// The first Alpenglow block (slot 459653008) is an exception to this rule.
// The timestamp observed by its transactions differs from both the block time
// recorded in the block itself and that recorded in its parent block:
//
//   Parent block time:      1792590840 (slot 459652999)
//   Transaction block time: 1792590842
//   Recorded block time:    1792590843 (slot 459653008)
//
// The timestamp observed by transactions in slot 459653008 was determined
// from the timestamp field of the PumpAMM Buy event emitted in the following
// transaction:
// https://explorer.solana.com/tx/4HDb3YS2pQMwrhkfskgt6PJsDviT2km7VB33N3991LPkBkomxZP9ELrMsb5k1EFXocpTD6WwDXhTwQ1ihxJrfex5
//
// Since the correct transaction block time cannot be derived from either
// block's recorded block time, we hardcode it to ensure accurate replay.
//
// Note: Alpenglow was activated at the beginning of epoch 1064 (start slot: 459648000),
//       with a 5,000-slot delay before the transition to the new consensus protocol.
//       The transition was scheduled for slot 459653000, but since the first eight slots were skipped,
//       the first block produced under Alpenglow was at slot 459653008.
//
// See also: https://github.com/anza-xyz/agave/issues/15441
//           https://docs.anza.xyz/consensus/alpenglow#clock-sysvar
const SOLANA_MAINNET_ALPENGLOW_FIRST_BLOCK_SLOT: u64 = 459653008;
const SOLANA_MAINNET_ALPENGLOW_FIRST_BLOCK_PARENT_BLOCK_BLOCK_TIME: i64 = 1792590840;
const SOLANA_MAINNET_ALPENGLOW_FIRST_BLOCK_TRANSACTION_BLOCK_TIME: i64 = 1792590842;

pub fn solana_mainnet_block_time_for_transaction_execution(current_slot: u64, current_block_block_time: i64, parent_block_block_time: i64) -> i64 {
    if current_slot < SOLANA_MAINNET_ALPENGLOW_FIRST_BLOCK_SLOT {
        // block time recorded in the CURRENT block
        current_block_block_time
    } else if current_slot == SOLANA_MAINNET_ALPENGLOW_FIRST_BLOCK_SLOT {
        assert_eq!(parent_block_block_time, SOLANA_MAINNET_ALPENGLOW_FIRST_BLOCK_PARENT_BLOCK_BLOCK_TIME); // ensure we're doing the right thing
        SOLANA_MAINNET_ALPENGLOW_FIRST_BLOCK_TRANSACTION_BLOCK_TIME
    } else {
        // block time recorded in the PARENT block
        parent_block_block_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transaction_block_time_around_the_first_alpenglow_block() {
        // Block height is not an input. It stays here to show that a slot gap is a skipped
        // slot range: height still increases by one, as from 459652999 to 459653008.
        //
        // slot, block height, block time recorded in the block, block time for transaction execution
        let blocks = [
            (459652997, 437687744, 1792590839, 1792590839),
            (459652998, 437687745, 1792590839, 1792590839),
            (459652999, 437687746, 1792590840, 1792590840),
            (459653008, 437687747, 1792590843, 1792590842),
            (459653009, 437687748, 1792590843, 1792590843),
            (459653010, 437687749, 1792590843, 1792590843),
            (459653011, 437687750, 1792590843, 1792590843),
            (459653012, 437687751, 1792590844, 1792590843),
            (459653013, 437687752, 1792590844, 1792590844),
        ];

        // blocks[0] is only the parent of the first checked block.
        for i in 1..blocks.len() {
            let (_, parent_block_height, parent_recorded_block_time, _) = blocks[i - 1];
            let (current_slot, current_block_height, current_recorded_block_time, expected) = blocks[i];
            assert_eq!(
                current_block_height,
                parent_block_height + 1,
                "slot {current_slot} continues the block-height sequence across skipped slots",
            );
            assert_eq!(
                solana_mainnet_block_time_for_transaction_execution(
                    current_slot,
                    current_recorded_block_time,
                    parent_recorded_block_time,
                ),
                expected,
                "slot {current_slot}",
            );
        }
    }
}

