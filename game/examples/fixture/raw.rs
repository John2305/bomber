//! RGB24 for long 60 Hz films. GPU readback can complete out of order.
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

pub struct Raw {
    file: BufWriter<File>,
    next: u32,
    waiting: BTreeMap<u32, Vec<u8>>,
}
impl Raw {
    pub fn open(file: &Path) -> Self {
        Self {
            file: BufWriter::new(File::create(file).expect("Open raw film")),
            next: 0,
            waiting: BTreeMap::new(),
        }
    }
    pub fn picture(&mut self, index: u32, bytes: Vec<u8>) {
        assert!(self.waiting.insert(index, bytes).is_none());
        while let Some(data) = self.waiting.remove(&self.next) {
            self.file.write_all(&data).expect("Write frame");
            self.next += 1;
        }
    }
    pub fn finish(&mut self, frames: u32) {
        assert_eq!(self.next, frames);
        self.file.flush().expect("Finish film");
    }
}
