//! Not quite base45
//!
//! Instead of encoding 2 bytes as 3 chars and wasting some space, use long integer math to squeeze everything
//!
//! Not particularly CPU-efficient, req. This won't blow up though, because we cap maximum length of the integer

use std::ops::AddAssign;

use crypto_bigint::{BitOps, CheckedMul, Limb, NonZero, Reciprocal, Zero};

use crate::bit_io::{BitRead, BitWrite};

const BASE: u32 = 45;

/// number of base45 chars that can be encoded in version 6 QR code with low error correction
///
/// pqrs can't read QR code versions 7 and up, so this is the upper limit of what is useful
pub const MAX_LEN: u32 = 195;
const BITS: u32 = 1072; // ceil(log2(BASE ** MAX_LEN)) + 1
const ROUNDED_BITS: u32 = BITS.next_multiple_of(64);

type BigIntType = crypto_bigint::Uint<{ crypto_bigint::nlimbs!(ROUNDED_BITS) }>;

const TABLE: [u8; BASE as usize] = *b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

const fn decode(v: u8) -> Option<u8> {
    Some(match v {
        b'0' => 0,
        b'1' => 1,
        b'2' => 2,
        b'3' => 3,
        b'4' => 4,
        b'5' => 5,
        b'6' => 6,
        b'7' => 7,
        b'8' => 8,
        b'9' => 9,
        b'A' => 10,
        b'B' => 11,
        b'C' => 12,
        b'D' => 13,
        b'E' => 14,
        b'F' => 15,
        b'G' => 16,
        b'H' => 17,
        b'I' => 18,
        b'J' => 19,
        b'K' => 20,
        b'L' => 21,
        b'M' => 22,
        b'N' => 23,
        b'O' => 24,
        b'P' => 25,
        b'Q' => 26,
        b'R' => 27,
        b'S' => 28,
        b'T' => 29,
        b'U' => 30,
        b'V' => 31,
        b'W' => 32,
        b'X' => 33,
        b'Y' => 34,
        b'Z' => 35,
        b' ' => 36,
        b'$' => 37,
        b'%' => 38,
        b'*' => 39,
        b'+' => 40,
        b'-' => 41,
        b'.' => 42,
        b'/' => 43,
        b':' => 44,
        _ => return None,
    })
}

fn encode(n: u8) -> Option<char> {
    let c = TABLE.get(n as usize).copied()? as u32;

    // SAFETY: the table is ASCII
    Some(unsafe { char::from_u32_unchecked(c) })
}

#[derive(Debug, thiserror::Error)]
#[error("Too much data to encode")]
pub struct Base45ishEncodeError;

pub struct Base45ishEncoder {
    number: BigIntType,
    position: u32,
}

impl Base45ishEncoder {
    pub fn new() -> Self {
        Self {
            number: BigIntType::ZERO,
            position: 0,
        }
    }

    pub fn finish(self, out: &mut String) -> Result<(), Base45ishEncodeError> {
        if self.position >= BITS {
            return Err(Base45ishEncodeError);
        }

        let start = out.len();

        let reciprocal = Reciprocal::new(NonZero::new(Limb::from_u32(BASE)).unwrap());

        let mut value = self.number;

        while value.is_zero().unwrap_u8() == 0 {
            let (new_value, rem) = value.div_rem_limb_with_reciprocal(&reciprocal);
            value = new_value;

            let digit = rem.0 as u8;

            out.push(encode(digit).unwrap());

            // this shouldn't really happen, as `BITS` check should be enough
            // but just in case
            if out.len() - start > MAX_LEN as usize {
                return Err(Base45ishEncodeError);
            }
        }

        Ok(())
    }
}

impl BitWrite for Base45ishEncoder {
    fn write_bit(&mut self, bit: bool) {
        if self.position < BITS {
            self.number.set_bit_vartime(self.position, bit.into());
            self.position += 1;
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Base45ishDecodeError {
    #[error("Too much data to decode")]
    Overflow,
    #[error("Invalid character encountered")]
    InvalidCharacter,
}

pub struct Base45ishDecoder {
    number: BigIntType,
    position: u32,
}

impl Base45ishDecoder {
    pub fn new(encoded: &[u8]) -> Result<Self, Base45ishDecodeError> {
        if encoded.len() > MAX_LEN as usize {
            return Err(Base45ishDecodeError::Overflow);
        }

        let mut number: BigIntType = BigIntType::ZERO;

        let modulo: BigIntType = BigIntType::from_u32(BASE);

        // go from the back!
        for c in encoded.iter().rev().copied() {
            let digit = decode(c).ok_or(Base45ishDecodeError::InvalidCharacter)?;
            number = number
                .checked_mul(&modulo)
                .into_option()
                .ok_or(Base45ishDecodeError::Overflow)?;
            number.add_assign(&BigIntType::from_u8(digit));
        }

        Ok(Self {
            number,
            position: 0,
        })
    }
}

impl BitRead for Base45ishDecoder {
    fn next_bit(&mut self) -> Option<bool> {
        if self.position >= BITS {
            return None;
        }

        let res = self.number.bit_vartime(self.position);
        self.position += 1;

        Some(res)
    }
}

#[test]
fn roundtrip() {
    let bits = [
        true, true, false, false, true, true, false, true, true, true, false, true, true, false,
        false, false, false, false, true, false, false, true, false, false, true, false, true,
        false, true, false, true, false, false, false, true, false, true, false, false, true, true,
        true, true, true, true, true, true, true, false, false, true, false, false, true, false,
        false, false, true, false, true, true, false, false, false, true, false, false, true,
        false, true, true, true, false, true, false, true, true, false, false, false, false, true,
        true, false, true, true, true, true, true, true, true, false, true, false, true, true,
        false, false, false, false, true, true, true, true, true, true, false, false, true, false,
        true, false, true, false, false, false, true, true, false, false, true, false, false, true,
        false, true, false, true, true, false, false, true, true, true, true, true, false, false,
        false, true, true, false, true, true, false, true, true, false, true, false, false, true,
        false, false, false, true, true, true, false, true, true, true, false, false, false, false,
        false, true, false, false, true, true, true, false, true, true, true, false, false, true,
        false, false, true, true, false, true, true, true, true, false, false, true, true, true,
        false, false, true, true, false, true, false, false, true, false, false, true, false,
        false, false, true, true, true, true, false, false, true, false, false, false, false,
        false, false, false, true, false, false, false, true, false, false, false, true, true,
        true, false, false, true, false, true, false, false, true, true, true, true, true, true,
        false, true, true, false, true, true, false, false, true, false, true, false, false, false,
        true, true, false, true, false, true, true, false, false, false, false, true, true, false,
        true, true, false, false, true, true, false, true, true, false, true, true, false, false,
        true, false, false, false, false, false, true, true, true, true, false, false, true, true,
        false, true, true, true, false, false, false, false, true, true, false, false, false,
        false, true, false, true, true, false, false, true, true, false, false, false, true, false,
        true, true, true, false, true, false, false, false, false, true, false, true, false, false,
        false, false, true, false, false, true, true, false, false, true, false, true, false,
        false, true, false, false, true, false, false, true, false, true, true, false, true, true,
        true, false, true, true, false, true, false, false, true, true, false, true, true, true,
        true, false, false, false, true, true, true, false, false, true, true, true, true, true,
        true, false, true, true, true, true, true, false, true, true, false, true, true, false,
        false, false, true, false, false, false, false, true, false, false, true, true, false,
        false, false, true, false, true, true, false, true, true, false, false, false, true, false,
        true, false, true, true, false, true, false, true, true, false, true, true, true, false,
        false, false, true, false, true, true, false, true, true, false, true, true, false, true,
        false, true, true, true, true, false, false, true, false, true, false, false, false, false,
        false, true, true, false, false, true, false, true, true, true, false, false, true, false,
        true, true, true, true, true, false, true, false, false, true, false, false, false, false,
        false, false, false, true, true, false, true, false, false, true, false, false, true, true,
        true, false, true, true, false, false, true, false, false, false, false, true, true, false,
        true, true, false, false, false, false, false, true, false, false, true, true, true, false,
        false, true, false, true, true, true, false, false, false, true, false, false, false,
        false, true, true, false, false, false, true, true, false, true, false, true, true, true,
        true, true, false, false, false, true, true, true, true, true, true, false, true, false,
        false, false, true, false, true, true, true, false, true, false, false, true, false, false,
        true, false, true, true, false, false, false, true, true, true, true, false, true, true,
        true, true, true, false, false, true, true, true, false, false, false, false, false, true,
        false, false, true, false, true, false, true, false, false, false, true, true, true, true,
        false, true, true, true, true, false, false, true, true, true, false, true, false, false,
        false, false, false, false, true, true, false, false, false, true, false, true, false,
        false, false, true, false, false, true, true, false, false, false, true, false, true,
        false, true, true, false, false, false, true, true, true, true, false, false, true, true,
        false, false, false, false, false, true, true, true, false, false, false, true, true, true,
        false, true, false, false, false, false, false, true, false, true, true, true, false, true,
        false, true, true, true, true, true, false, false, true, true, false, false, true, true,
        true, true, true, true, true, false, false, false, true, false, false, true, true, false,
        true, false, false, true, false, false, false, true, true, false, true, false, true, true,
        true, false, true, false, true, false, true, true, true, true, false, true, true, false,
        true, true, true, false, true, true, false, true, true, false, true, true, false, true,
        true, false, true, true, true, false, false, false, false, true, false, true, true, false,
        false, false, true, true, false, false, true, false, false, false, false, true, false,
        true, false, true, true, false, true, false, false, false, false, true, false, false,
        false, false, false, false, true, false, true, false, false, true, true, false, false,
        true, false, true, true, true, false, false, false, true, false, false, true, true, true,
        false, true, false, true, false, false, true, false, false, false, false, true, true, true,
        false, false, true, false, true, false, true, false, false, true, true, false, true, true,
        false, true, true, false, false, false, true, true, false, true, true, false, false, true,
        true, true, false, false, false, true, false, false, false, true, false, false, false,
        false, true, true, true, false, false, true, false, true, true, true, true, false, true,
        true, false, false, true, false, true, false, false, true, true, true, true, true, true,
        false, false, true, false, true, false, true, false, true, true, true, false, false, false,
        true, true, false, true, true, true, true, true, true, true, false, true, true, false,
        false, true, true, true, true, false, true, false, true, false, true, true, false, false,
        false, true, true, false, false, false, true, true, false, false, false, true, false,
        false, false, false, false, false, true, false, true, true, false, true, true, false, true,
        false, true, true, true, true, false, true, true, false, true, true, true, true, true,
        false, false, false, false, false, false, false, true, false, true, true, true, false,
        false, false, false, false, false, false, false, false, false, false, true, true, false,
        true, true, true, true, false, false, false, false, true, false, true,
    ];

    let mut enc = Base45ishEncoder::new();
    for bit in bits {
        enc.write_bit(bit)
    }

    dbg!(&enc.number);

    let mut encoded = String::new();
    enc.finish(&mut encoded).unwrap();

    dbg!(&encoded);

    let mut dec = Base45ishDecoder::new(encoded.as_bytes()).unwrap();

    dbg!(&dec.number);

    let mut decoded = Vec::new();
    while let Some(bit) = dec.next_bit() {
        // we don't have a way to reliably detect end-of-file
        // this is fine, the range coder will handle this for us
        if decoded.len() >= bits.len() {
            break;
        }
        decoded.push(bit);
    }

    assert_eq!(bits.as_slice(), &decoded);

    println!("{:?}", encoded);
    println!("{} characters", encoded.len());
}
