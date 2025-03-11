//! The [`Encoder`] half of the arithmetic coding library.

use std::{borrow::Borrow, ops::Range};

use arithmetic_coding_core::{BitStore, Model};

use crate::{bit_io::BitWrite, codec::common};
// this algorithm is derived from this article - https://marknelson.us/posts/2014/10/19/data-compression-with-arithmetic-coding.html

/// An arithmetic encoder
///
/// An arithmetic decoder converts a stream of symbols into a stream of bits,
/// using a predictive [`Model`].
#[derive(Debug)]
pub struct Encoder<'a, B, W>
where
    B: BitStore,
    W: BitWrite,
{
    state: State<'a, B, W>,
}

impl<'a, B, W> Encoder<'a, B, W>
where
    B: BitStore,
    W: BitWrite,
{
    /// Construct a new [`Encoder`] with a custom precision.
    ///
    /// # Panics
    ///
    /// The calculation of the number of bits used for 'precision' is subject to
    /// the following constraints:
    ///
    /// - The total available bits is [`BitStore::BITS`]
    /// - The precision must use at least 2 more bits than that needed to
    ///   represent [`Model::denominator`]
    ///
    /// If these constraints cannot be satisfied this method will panic in debug
    /// builds
    pub fn new(bitwriter: &'a mut W, precision: u32) -> Self {
        Self {
            state: State::new(precision, bitwriter),
        }
    }

    /// Encode a symbol into the provided output.
    ///
    /// When you finish encoding symbols, you must manually encode an EOF symbol
    /// by calling [`Encoder::encode`] with `None`.
    ///
    /// The internal buffer must be manually flushed using [`Encoder::flush`].
    ///
    /// # Errors
    ///
    /// This method can fail if the underlying [`BitWrite`] cannot be written
    /// to.
    pub fn encode<M>(
        &mut self,
        model: &mut M,
        symbol: Option<&M::Symbol>,
    ) -> Result<(), M::ValueError>
    where
        M: Model<B = B>,
    {
        #[cfg(debug_assertions)]
        common::assert_precision_sufficient::<M>(
            model.max_denominator(),
            self.state.state.precision,
        );

        let p = model.probability(symbol)?;
        let denominator = model.denominator();
        debug_assert!(
            denominator <= model.max_denominator(),
            "denominator is greater than maximum!"
        );

        self.state.scale(p, denominator);
        model.update(symbol);

        Ok(())
    }

    pub fn encode_one<M>(
        &mut self,
        mut model: M,
        symbol: impl Borrow<M::Symbol>,
    ) -> Result<(), M::ValueError>
    where
        M: Model<B = B>,
    {
        self.encode(&mut model, Some(symbol.borrow()))
    }

    pub fn encode_seq<M, I>(
        &mut self,
        mut model: M,
        symbols: impl IntoIterator<Item = I>,
    ) -> Result<(), M::ValueError>
    where
        M: Model<B = B>,
        I: Borrow<M::Symbol>,
    {
        for symbol in symbols {
            self.encode(&mut model, Some(symbol.borrow()))?;
        }
        self.encode(&mut model, None)?;

        Ok(())
    }

    /// Flush any pending bits from the buffer
    ///
    /// This method must be called when you finish writing symbols to a stream
    /// of bits. This is called automatically when you use
    /// [`Encoder::encode_all`].
    ///
    /// # Errors
    ///
    /// This method can fail if the underlying [`BitWrite`] cannot be written
    /// to.
    pub fn flush(&mut self) {
        self.state.flush()
    }
}

/// A convenience struct which stores the internal state of an [`Encoder`].
#[derive(Debug)]
struct State<'a, B, W>
where
    B: BitStore,
    W: BitWrite,
{
    state: common::State<B>,
    pending: u32,
    output: &'a mut W,
}

impl<'a, B, W> State<'a, B, W>
where
    B: BitStore,
    W: BitWrite,
{
    /// Manually construct a [`State`].
    ///
    /// Normally this would be done automatically using the [`Encoder::new`]
    /// method.
    pub fn new(precision: u32, output: &'a mut W) -> Self {
        let state = common::State::new(precision);
        let pending = 0;

        Self {
            state,
            pending,
            output,
        }
    }

    fn scale(&mut self, p: Range<B>, denominator: B) {
        self.state.scale(p, denominator);
        self.normalise()
    }

    fn normalise(&mut self) {
        while self.state.high < self.state.half() || self.state.low >= self.state.half() {
            if self.state.high < self.state.half() {
                self.emit(false);
                self.state.high <<= 1;
                self.state.low <<= 1;
            } else {
                self.emit(true);
                self.state.low = (self.state.low - self.state.half()) << 1;
                self.state.high = (self.state.high - self.state.half()) << 1;
            }
        }

        while self.state.low >= self.state.quarter()
            && self.state.high < (self.state.three_quarter())
        {
            self.pending += 1;
            self.state.low = (self.state.low - self.state.quarter()) << 1;
            self.state.high = (self.state.high - self.state.quarter()) << 1;
        }
    }

    fn emit(&mut self, bit: bool) {
        self.output.write_bit(bit);
        for _ in 0..self.pending {
            self.output.write_bit(!bit);
        }
        self.pending = 0;
    }

    /// Flush the internal buffer and write all remaining bits to the output.
    /// This method MUST be called when you finish writing symbols to ensure
    /// they are fully written to the output.
    ///
    /// # Errors
    ///
    /// This method can fail if the output cannot be written to
    pub fn flush(&mut self) {
        self.pending += 1;
        if self.state.low <= self.state.quarter() {
            self.emit(false);
        } else {
            self.emit(true);
        }
    }
}
