//! The in-memory generator against the randomness port's contract.

use parley_vous_core::memory::MemoryRandomness;
use parley_vous_core::port::Randomness;

// Oracle: the reference SplitMix64 (Vigna, splitmix64.c), whose first three outputs from seed 0
// are these; each output fills eight bytes, least significant first.
const SEED_0: [u64; 3] = [
    0xE220_A839_7B1D_CDAF,
    0x6E78_9E6A_A1B9_65F4,
    0x06C4_5D18_8009_454F,
];

#[test]
fn fill_gives_the_reference_bytes_for_seed_0() {
    let mut random = MemoryRandomness::from_seed(0);
    let mut bytes = [0u8; 16];
    random.fill(&mut bytes);
    let expected: Vec<u8> = SEED_0[..2].iter().flat_map(|x| x.to_le_bytes()).collect();
    assert_eq!(bytes.to_vec(), expected);
}

#[test]
fn fill_of_a_length_not_a_multiple_of_eight_uses_the_start_of_the_last_output() {
    let mut random = MemoryRandomness::from_seed(0);
    let mut bytes = [0u8; 10];
    random.fill(&mut bytes);
    let expected: Vec<u8> = SEED_0[..2]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .take(10)
        .collect();
    assert_eq!(bytes.to_vec(), expected);
}

#[test]
fn a_second_fill_continues_the_sequence() {
    let mut random = MemoryRandomness::from_seed(0);
    random.fill(&mut [0u8; 16]);
    let mut bytes = [0u8; 8];
    random.fill(&mut bytes);
    assert_eq!(bytes, SEED_0[2].to_le_bytes());
}
