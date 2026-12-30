#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Repeat {
    #[default]
    Off,
    One,
    All,
}

#[derive(Debug, Default)]
pub struct Queue {
    items: Vec<String>,
    index: usize,
    pub repeat: Repeat,
}

impl Queue {
    pub fn add(&mut self, path: impl Into<String>) {
        self.items.push(path.into());
    }

    pub fn current(&self) -> Option<&str> {
        self.items.get(self.index).map(String::as_str)
    }

    /// Manual "next" button.
    pub fn next(&mut self) -> Option<&str> {
        if self.index + 1 < self.items.len() {
            self.index += 1;
        } else if self.repeat == Repeat::All {
            self.index = 0;
        } else {
            return None;
        }
        self.current()
    }

    pub fn previous(&mut self) -> Option<&str> {
        self.index = self.index.saturating_sub(1);
        self.current()
    }

    /// Called when a track finishes by itself.
    pub fn track_ended(&mut self) -> Option<&str> {
        if self.repeat == Repeat::One {
            self.current()
        } else {
            self.next()
        }
    }

    pub fn remove(&mut self, at: usize) {
        if at >= self.items.len() {
            return;
        }
        self.items.remove(at);
        if at < self.index || self.index >= self.items.len() {
            self.index = self.index.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Queue {
        let mut q = Queue::default();
        q.add("a.mp3");
        q.add("b.flac");
        q
    }

    #[test]
    fn stops_at_end_without_repeat() {
        let mut q = sample();
        assert_eq!(q.next(), Some("b.flac"));
        assert_eq!(q.next(), None);
    }

    #[test]
    fn repeat_all_wraps() {
        let mut q = sample();
        q.repeat = Repeat::All;
        q.next();
        assert_eq!(q.next(), Some("a.mp3"));
    }

    #[test]
    fn repeat_one_keeps_track() {
        let mut q = sample();
        q.repeat = Repeat::One;
        assert_eq!(q.track_ended(), Some("a.mp3"));
    }

    #[test]
    fn removing_earlier_item_keeps_current() {
        let mut q = sample();
        q.next();
        q.remove(0);
        assert_eq!(q.current(), Some("b.flac"));
    }
}
