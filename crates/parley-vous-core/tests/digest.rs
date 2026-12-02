//! SHA-256 against the FIPS 180-4 examples and `hashlib`'s answers: ten lengths of one byte around the padding boundaries, and two lengths of an input that does not repeat.

#![allow(clippy::unwrap_used, reason = "test code fails loudly")]

use parley_vous_core::digest::sha256_hex;

#[test]
fn the_standards_examples() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256_hex(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn lengths_around_the_padding_boundaries() {
    for (n, want) in [
        (
            1,
            "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",
        ),
        (
            55,
            "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
        ),
        (
            56,
            "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
        ),
        (
            57,
            "f13b2d724659eb3bf47f2dd6af1accc87b81f09f59f2b75e5c0bed6589dfe8c6",
        ),
        (
            63,
            "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
        ),
        (
            64,
            "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
        ),
        (
            65,
            "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
        ),
        (
            119,
            "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb",
        ),
        (
            120,
            "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c",
        ),
        (
            128,
            "6836cf13bac400e9105071cd6af47084dfacad4e5e302c94bfed24e013afb73e",
        ),
    ] {
        assert_eq!(sha256_hex(&vec![b'a'; n]), want, "{n} bytes");
    }
}

/// The input is `((i * 131) + (i >> 8) * 7 + 3) & 255` for `i` from 0, so it does not repeat a
/// block, and the first wrong length of a truncated bit counter is far above a million bytes: a
/// known answer from `hashlib` for two lengths of it, one with a partial last block. Ten lengths of
/// one byte above, two of this here: that is what is pinned, not every length.
fn stepped(len: usize) -> Vec<u8> {
    (0..len)
        .map(|i| u8::try_from(((i * 131) + (i >> 8) * 7 + 3) & 255).unwrap())
        .collect()
}

#[test]
fn input_that_does_not_repeat() {
    assert_eq!(
        sha256_hex(&stepped(200)),
        "0d06349e904a9a849b7fad02672df7e57ed2dfc489b76003e1b4106d11d9ba0f"
    );
    assert_eq!(
        sha256_hex(&stepped(1_000_003)),
        "f4ce84dc7e9a904363c3468eee4f198b053f9ddf974f90233b0912f36e309981"
    );
}
