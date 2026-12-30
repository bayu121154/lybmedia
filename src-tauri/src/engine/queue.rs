use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub enum Repeat {
    #[default]
    Off,
    One,
    All,
}

impl Repeat {
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Debug, Default)]
pub struct Queue {
    items: Vec<String>,
    order: Vec<usize>,
    cursor: usize,
    pub repeat: Repeat,
    pub shuffle: bool,
}

impl Queue {
    pub fn replace(&mut self, paths: Vec<String>) {
        self.items = paths;
        self.rebuild_order(None);
    }

    pub fn add_many(&mut self, paths: Vec<String>) {
        let was_empty = self.items.is_empty();
        let start = self.items.len();
        self.items.extend(paths);
        if was_empty {
            self.rebuild_order(None);
        } else {
            self.order.extend(start..self.items.len());
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn position(&self) -> usize {
        if self.items.is_empty() { 0 } else { self.cursor + 1 }
    }

    pub fn current(&self) -> Option<&str> {
        self.order.get(self.cursor).and_then(|&i| self.items.get(i)).map(String::as_str)
    }

    pub fn has_next(&self) -> bool {
        !self.order.is_empty() && (self.cursor + 1 < self.order.len() || self.repeat == Repeat::All)
    }

    pub fn has_prev(&self) -> bool {
        !self.order.is_empty() && (self.cursor > 0 || self.repeat == Repeat::All)
    }

    pub fn next(&mut self) -> Option<&str> {
        if self.cursor + 1 < self.order.len() {
            self.cursor += 1;
        } else if self.repeat == Repeat::All && !self.order.is_empty() {
            self.cursor = 0;
        } else {
            return None;
        }
        self.current()
    }

    pub fn previous(&mut self) -> Option<&str> {
        if self.order.is_empty() {
            return None;
        }
        if self.cursor > 0 {
            self.cursor -= 1;
        } else if self.repeat == Repeat::All {
            self.cursor = self.order.len() - 1;
        }
        self.current()
    }

    pub fn track_ended(&mut self) -> Option<&str> {
        if self.repeat == Repeat::One { self.current() } else { self.next() }
    }

    pub fn set_shuffle(&mut self, on: bool) {
        if self.shuffle == on {
            return;
        }
        self.shuffle = on;
        let current = self.order.get(self.cursor).copied();
        self.rebuild_order(current);
    }

    fn rebuild_order(&mut self, keep_first: Option<usize>) {
        let n = self.items.len();
        if n == 0 {
            self.order.clear();
            self.cursor = 0;
            return;
        }
        if !self.shuffle {
            self.order = (0..n).collect();
            self.cursor = keep_first.filter(|&i| i < n).unwrap_or(0);
            return;
        }
        let head = keep_first.filter(|&i| i < n);
        let mut rest: Vec<usize> = (0..n).filter(|&i| Some(i) != head).collect();
        let mut seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
            | 1;
        for i in (1..rest.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let j = (seed as usize) % (i + 1);
            rest.swap(i, j);
        }
        self.order = match head {
            Some(h) => std::iter::once(h).chain(rest).collect(),
            None => rest,
        };
        self.cursor = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Queue {
        let mut q = Queue::default();
        q.replace(vec!["a.mp3".into(), "b.flac".into(), "c.wav".into()]);
        q
    }

    #[test]
    fn stops_at_end_without_repeat() {
        let mut q = sample();
        assert_eq!(q.next(), Some("b.flac"));
        assert_eq!(q.next(), Some("c.wav"));
        assert_eq!(q.next(), None);
    }

    #[test]
    fn repeat_all_wraps_both_ways() {
        let mut q = sample();
        q.repeat = Repeat::All;
        assert_eq!(q.previous(), Some("c.wav"));
        assert_eq!(q.next(), Some("a.mp3"));
    }

    #[test]
    fn repeat_one_keeps_track() {
        let mut q = sample();
        q.repeat = Repeat::One;
        assert_eq!(q.track_ended(), Some("a.mp3"));
    }

    #[test]
    fn shuffle_keeps_current_track() {
        let mut q = sample();
        q.next();
        q.set_shuffle(true);
        assert_eq!(q.current(), Some("b.flac"));
        assert_eq!(q.len(), 3);
        q.set_shuffle(false);
        assert_eq!(q.current(), Some("b.flac"));
    }
}

#[derive(Debug, Serialize)]
pub struct QueueItem {
    pub name: String,
    pub current: bool,
    pub path: String,
}

impl Queue {
    pub fn list(&self) -> Vec<QueueItem> {
        self.order
            .iter()
            .enumerate()
            .map(|(at, &i)| QueueItem {
                name: std::path::Path::new(&self.items[i])
                    .file_stem()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| self.items[i].clone()),
                current: at == self.cursor,
                path: self.items[i].clone(),
            })
            .collect()
    }

    pub fn jump(&mut self, at: usize) -> bool {
        let valid = at < self.order.len();
        if valid {
            self.cursor = at;
        }
        valid
    }

    /// Removes an entry (by play order). Returns true if it was the current one.
    pub fn remove(&mut self, at: usize) -> bool {
        if at >= self.order.len() {
            return false;
        }
        let item = self.order.remove(at);
        self.items.remove(item);
        for i in self.order.iter_mut().filter(|i| **i > item) {
            *i -= 1;
        }
        let was_current = at == self.cursor;
        if at < self.cursor {
            self.cursor -= 1;
        }
        self.cursor = self.cursor.min(self.order.len().saturating_sub(1));
        was_current
    }
}

#[cfg(test)]
mod remove_tests {
    use super::*;

    #[test]
    fn jump_and_remove() {
        let mut q = Queue::default();
        q.replace(vec!["a.mp3".into(), "b.mp3".into(), "c.mp3".into()]);
        assert!(q.jump(1));
        assert!(!q.remove(0));
        assert_eq!(q.current(), Some("b.mp3"));
        assert!(q.remove(0));
        assert_eq!(q.current(), Some("c.mp3"));
        assert_eq!(q.list().len(), 1);
    }
}

impl Queue {
    pub fn replace_at(&mut self, paths: Vec<String>, start: usize) {
        self.items = paths;
        self.rebuild_order(Some(start));
    }
}

impl Queue {
    /// Items in original order, plus the index of the current one.
    pub fn snapshot(&self) -> (Vec<String>, usize) {
        (self.items.clone(), self.order.get(self.cursor).copied().unwrap_or(0))
    }
}
