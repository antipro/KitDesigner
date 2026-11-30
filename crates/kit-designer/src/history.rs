use gxml_render::GxmlDocument;

const MAX_HISTORY: usize = 100;

/// Snapshot-based Undo/Redo stack for GXML documents.
pub struct HistoryStack {
    undo_stack: Vec<GxmlDocument>,
    redo_stack: Vec<GxmlDocument>,
    saved_xml: String,
}

impl HistoryStack {
    pub fn new(initial: &GxmlDocument) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            saved_xml: initial.to_xml_string(),
        }
    }

    pub fn push(&mut self, previous: GxmlDocument) {
        self.undo_stack.push(previous);
        if self.undo_stack.len() > MAX_HISTORY {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: &GxmlDocument) -> Option<GxmlDocument> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(current.clone());
        Some(prev)
    }

    pub fn redo(&mut self, current: &GxmlDocument) -> Option<GxmlDocument> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current.clone());
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn reset(&mut self, doc: &GxmlDocument) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.saved_xml = doc.to_xml_string();
    }

    pub fn mark_saved(&mut self, doc: &GxmlDocument) {
        self.saved_xml = doc.to_xml_string();
    }

    pub fn is_dirty(&self, doc: &GxmlDocument) -> bool {
        doc.to_xml_string() != self.saved_xml
    }
}
