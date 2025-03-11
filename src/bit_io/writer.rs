use core::convert::From;

use crate::bit_io::{
    BitWrite,
    bit_queue::{BigEndian, BitQueue},
};

/// For writing bit values to an underlying stream in a given endianness.
///
/// Because this only writes whole bytes to the underlying stream,
/// it is important that output is byte-aligned before the bitstream
/// writer's lifetime ends.
/// **Partial bytes will be lost** if the writer is disposed of
/// before they can be written.
#[derive(Debug)]
pub struct BitWriter {
    writer: Vec<u8>,
    bitqueue: BitQueue<BigEndian, u8>,
}

impl BitWriter {
    /// Creates a new [`BitWriter`]
    pub fn new() -> BitWriter {
        BitWriter {
            writer: Vec::new(),
            bitqueue: BitQueue::new(),
        }
    }

    #[inline]
    pub fn finish(mut self) -> Vec<u8> {
        self.byte_align();

        self.writer
    }

    /// Consumes writer and returns any un-written partial byte
    /// as a `(bits, value)` tuple.
    #[inline(always)]
    pub fn into_unwritten(self) -> (u32, u8) {
        (self.bitqueue.len(), self.bitqueue.value())
    }

    #[inline(always)]
    fn byte_aligned(&self) -> bool {
        self.bitqueue.is_empty()
    }

    pub fn byte_align(&mut self) {
        while !self.byte_aligned() {
            self.write_bit(false);
        }
    }
}

impl BitWrite for BitWriter {
    fn write_bit(&mut self, bit: bool) {
        self.bitqueue.push(1, u8::from(bit));
        if self.bitqueue.is_full() {
            self.writer.push(self.bitqueue.pop(8));
        }
    }
}
