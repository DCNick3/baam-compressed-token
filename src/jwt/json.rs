use struson::{reader::JsonReader, writer::JsonWriter};

use crate::jwt::errors::JwtParseError;

pub struct JwtObjectStreamReader<'a> {
    inner: struson::reader::JsonStreamReader<std::io::Cursor<&'a [u8]>>,
}

impl<'a> JwtObjectStreamReader<'a> {
    pub fn new(data: &'a [u8]) -> Result<Self, JwtParseError> {
        let mut inner = struson::reader::JsonStreamReader::new(std::io::Cursor::new(data));

        inner.begin_object()?;

        Ok(Self { inner })
    }

    fn name(&mut self, name: &str) -> Result<(), JwtParseError> {
        let actual_name = self.inner.next_name()?;
        if actual_name != name {
            return Err(JwtParseError::UnexpectedField {
                expected: name.to_string(),
                found: actual_name.to_string(),
            });
        }
        Ok(())
    }

    pub fn string(&mut self, name: &str) -> Result<String, JwtParseError> {
        self.name(name)?;
        Ok(self.inner.next_string()?)
    }

    pub fn number(&mut self, name: &str) -> Result<u64, JwtParseError> {
        self.name(name)?;
        Ok(self.inner.next_number()??)
    }

    pub fn finish(mut self) -> Result<(), JwtParseError> {
        self.inner.end_object()?;

        let pos = self.inner.reader_mut().position();
        let len = self.inner.reader_mut().get_mut().len() as u64;
        if pos != len {
            return Err(JwtParseError::ExpectedEof);
        }

        Ok(())
    }
}

pub struct JwtObjectStreamWriter<'a> {
    inner: struson::writer::JsonStreamWriter<&'a mut Vec<u8>>,
}

impl<'a> JwtObjectStreamWriter<'a> {
    pub fn new(sink: &'a mut Vec<u8>) -> Self {
        let mut inner = struson::writer::JsonStreamWriter::new(sink);

        // we are using vec, IO errors are not a concern
        inner.begin_object().unwrap();

        Self { inner }
    }

    pub fn string(&mut self, name: &str, value: &str) {
        self.inner.name(name).unwrap();
        self.inner.string_value(value).unwrap();
    }

    pub fn number(&mut self, name: &str, value: u64) {
        self.inner.name(name).unwrap();
        self.inner.number_value(value).unwrap();
    }

    pub fn finish(mut self) {
        self.inner.end_object().unwrap();
        self.inner.finish_document().unwrap();
    }
}
