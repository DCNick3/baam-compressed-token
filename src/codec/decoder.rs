//! The [`Decoder`] half of the arithmetic coding library.

use std::ops::Range;

use arithmetic_coding_core::{BitStore, Model};

use crate::{bit_io::BitRead, codec::common};
// this algorithm is derived from this article - https://marknelson.us/posts/2014/10/19/data-compression-with-arithmetic-coding.html

/// An arithmetic decoder
///
/// An arithmetic decoder converts a stream of bytes into a stream of some
/// output symbol, using a predictive [`Model`].
#[derive(Debug)]
pub struct Decoder<'a, B, R>
where
    B: BitStore,
    R: BitRead,
{
    state: State<'a, B, R>,
}

impl<'a, B, R> Decoder<'a, B, R>
where
    B: BitStore,
    R: BitRead,
{
    pub fn new(input: &'a mut R, precision: u32) -> Self {
        Self {
            state: State::new(input, precision),
        }
    }

    /// Read the next symbol from the stream of bits
    ///
    /// This method will return `None` when EOF is reached.
    ///
    /// # Errors
    ///
    /// This method can fail if the underlying [`BitRead`] cannot be read from.
    pub fn decode<M>(&mut self, model: &mut M) -> Option<M::Symbol>
    where
        M: Model<B = B>,
    {
        #[cfg(debug_assertions)]
        common::assert_precision_sufficient::<M>(
            model.max_denominator(),
            self.state.state.precision,
        );

        self.state.initialise();

        let denominator = model.denominator();
        debug_assert!(
            denominator <= model.max_denominator(),
            "denominator is greater than maximum!"
        );
        let value = self.state.value(denominator);
        let symbol = model.symbol(value);

        let p = model
            .probability(symbol.as_ref())
            .expect("this should not be able to fail. Check the implementation of the model.");

        self.state.scale(p, denominator);
        model.update(symbol.as_ref());

        symbol
    }

    pub fn decode_one<M>(&mut self, mut model: M) -> M::Symbol
    where
        M: Model<B = B>,
    {
        self.decode(&mut model)
            .expect("Read EOF symbol in decode_one")
    }

    pub fn decode_seq<M>(&mut self, mut model: M) -> Vec<M::Symbol>
    where
        M: Model<B = B>,
    {
        let mut symbols = Vec::new();

        while let Some(symbol) = self.decode(&mut model) {
            symbols.push(symbol);
        }

        symbols
    }
}

/// A convenience struct which stores the internal state of an [`Decoder`].
#[derive(Debug)]
struct State<'a, B, R>
where
    B: BitStore,
    R: BitRead,
{
    state: common::State<B>,
    input: &'a mut R,
    x: B,
    uninitialised: bool,
}

impl<'a, B, R> State<'a, B, R>
where
    B: BitStore,
    R: BitRead,
{
    /// todo
    pub fn new(input: &'a mut R, precision: u32) -> Self {
        let state = common::State::new(precision);
        let x = B::ZERO;

        Self {
            state,
            input,
            x,
            uninitialised: true,
        }
    }

    fn normalise(&mut self) {
        while self.state.high < self.state.half() || self.state.low >= self.state.half() {
            if self.state.high < self.state.half() {
                self.state.high <<= 1;
                self.state.low <<= 1;
                self.x <<= 1;
            } else {
                // self.low >= self.half()
                self.state.low = (self.state.low - self.state.half()) << 1;
                self.state.high = (self.state.high - self.state.half()) << 1;
                self.x = (self.x - self.state.half()) << 1;
            }

            if self.input.next_bit() == Some(true) {
                self.x += B::ONE;
            }
        }

        while self.state.low >= self.state.quarter()
            && self.state.high < (self.state.three_quarter())
        {
            self.state.low = (self.state.low - self.state.quarter()) << 1;
            self.state.high = (self.state.high - self.state.quarter()) << 1;
            self.x = (self.x - self.state.quarter()) << 1;

            if self.input.next_bit() == Some(true) {
                self.x += B::ONE;
            }
        }
    }

    fn scale(&mut self, p: Range<B>, denominator: B) {
        self.state.scale(p, denominator);
        self.normalise()
    }

    fn value(&self, denominator: B) -> B {
        let range = self.state.high - self.state.low + B::ONE;
        ((self.x - self.state.low + B::ONE) * denominator - B::ONE) / range
    }

    fn fill(&mut self) {
        for _ in 0..self.state.precision {
            self.x <<= 1;
            if self.input.next_bit() == Some(true) {
                self.x += B::ONE;
            }
        }
    }

    fn initialise(&mut self) {
        if self.uninitialised {
            self.fill();
            self.uninitialised = false;
        }
    }
}
