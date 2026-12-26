use keybinds::{KeyInput, KeySeq, Mods};

#[derive(Clone, Default)]
pub struct Recording {
    pub target: Option<usize>,
    pub buf: Vec<KeyInput>,
    pub last: f64,
    pub area: Option<egui::Rect>,
    pub mods: Option<Mods>,
}

impl Recording {
    /// Writes the buffer into its slot and stops recording.
    pub fn commit(&mut self, seqs: &mut Vec<KeySeq>) -> bool {
        let rec = std::mem::take(self);
        let Some(idx) = rec.target else { return false };
        if rec.buf.is_empty() {
            return false;
        }
        let seq: KeySeq = rec.buf.into_iter().collect();
        if seqs.contains(&seq) {
            return false;
        }
        match seqs.get_mut(idx) {
            Some(slot) => *slot = seq,
            None => seqs.push(seq),
        }
        true
    }
}

