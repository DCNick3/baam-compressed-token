use crate::bit_io::{
    BitRead,
    bit_queue::{BigEndian, BitQueue},
};

type Iter<'a> = std::iter::Copied<std::slice::Iter<'a, u8>>;

/// For reading non-aligned bits from a stream of bytes in a given endianness.
///
/// This will read exactly as many whole bytes needed to return
/// the requested number of bits.  It may cache up to a single partial byte
/// but no more.
#[derive(Clone, Debug)]
pub struct BitReader<'a> {
    reader: Iter<'a>,
    bitqueue: BitQueue<BigEndian, u8>,
}

impl<'a> BitReader<'a> {
    /// Creates a new [`BitReader`]
    pub fn new(data: &[u8]) -> BitReader {
        BitReader {
            reader: data.iter().copied(),
            bitqueue: BitQueue::new(),
        }
    }

    /// Consumes reader and returns any un-read partial byte
    /// as a `(bits, value)` tuple.
    #[inline]
    pub fn into_unread(self) -> (u32, u8) {
        (self.bitqueue.len(), self.bitqueue.value())
    }

    #[inline]
    #[expect(unused)]
    fn byte_aligned(&self) -> bool {
        self.bitqueue.is_empty()
    }

    #[inline]
    #[expect(unused)]
    fn byte_align(&mut self) {
        self.bitqueue.clear()
    }
}

impl<'a> BitRead for BitReader<'a> {
    fn next_bit(&mut self) -> Option<bool> {
        if self.bitqueue.is_empty() {
            self.bitqueue.set(self.reader.next()?, 8);
        }
        Some(self.bitqueue.pop(1) == 1)
    }
}
