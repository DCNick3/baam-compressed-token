//! Based on `bitstream-io` crate. Removed support for std::io traits & simplified the `BitRead` and `BitWrite` traits

mod bit_queue;
mod reader;
mod writer;

pub trait BitRead {
    fn next_bit(&mut self) -> Option<bool>;
}
pub trait BitWrite {
    fn write_bit(&mut self, bit: bool);
}

pub use reader::BitReader;
pub use writer::BitWriter;
