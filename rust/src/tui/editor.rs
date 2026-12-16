use tinybuilder::{application::INPUT_BYTES, terminal};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Default)]
pub(super) struct Editor {
    pub text: String,
    pub cursor: usize,
}

impl Editor {
    pub fn insert(&mut self, value: &str) -> Result<(), &'static str> {
        if value.len() > INPUT_BYTES - self.text.len() {
            return Err("Input limit: 8192 bytes");
        }
        if value.split('\n').any(|line| terminal(line) != line) {
            return Err("Control characters rejected");
        }
        self.text.insert_str(self.cursor, value);
        self.cursor += value.len();
        // Insertion or deletion can join two clusters across the cursor.
        self.snap_forward();
        Ok(())
    }

    fn snap_forward(&mut self) {
        self.cursor = self
            .text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .find(|i| *i >= self.cursor)
            .unwrap_or(self.text.len());
    }

    pub fn left(&mut self) {
        self.cursor = self.text[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(i, _)| i);
    }

    pub fn right(&mut self) {
        if let Some(next) = self.text[self.cursor..].graphemes(true).next() {
            self.cursor += next.len();
        }
    }

    pub fn delete(&mut self, backward: bool) {
        let old = self.cursor;
        if backward {
            self.left();
        } else {
            self.right();
        }
        let start = old.min(self.cursor);
        self.text.replace_range(start..old.max(self.cursor), "");
        self.cursor = start;
        self.snap_forward();
    }
}
