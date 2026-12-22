//! Fixed-capacity lists keep a whole match in one flat, copyable value. Search
//! copies a position thousands of times per decision, so nothing here allocates.
use std::ops::{Deref, DerefMut};

#[derive(Clone, Copy)]
pub struct List<T, const N: usize> {
    items: [T; N],
    len: u8,
}

impl<T: Copy + Default, const N: usize> Default for List<T, N> {
    fn default() -> Self {
        Self {
            items: [T::default(); N],
            len: 0,
        }
    }
}

impl<T: Copy, const N: usize> List<T, N> {
    pub fn full(&self) -> bool {
        usize::from(self.len) == N
    }
    /// False when there is no room. The caller decides what overflow means.
    pub fn push(&mut self, item: T) -> bool {
        self.insert(self.len(), item)
    }
    pub fn insert(&mut self, at: usize, item: T) -> bool {
        if self.full() {
            return false;
        }
        let end = self.len();
        self.items.copy_within(at..end, at + 1);
        self.items[at] = item;
        self.len += 1;
        true
    }
    pub fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        Some(self.items[usize::from(self.len)])
    }
    pub fn remove(&mut self, at: usize) -> T {
        let item = self[at];
        let end = self.len();
        self.items.copy_within(at + 1..end, at);
        self.len -= 1;
        item
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
}

impl<T, const N: usize> Deref for List<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.items[..usize::from(self.len)]
    }
}
impl<T, const N: usize> DerefMut for List<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.items[..usize::from(self.len)]
    }
}
impl<T: std::fmt::Debug, const N: usize> std::fmt::Debug for List<T, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
impl<T: PartialEq, const N: usize> PartialEq for List<T, N> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_survives_inserts_and_removals() {
        let mut list = List::<u8, 3>::default();
        assert!(list.push(1) && list.push(3) && list.insert(1, 2));
        assert!(!list.push(4));
        assert_eq!(*list, [1, 2, 3]);
        assert_eq!(list.remove(0), 1);
        assert_eq!(*list, [2, 3]);
        assert_eq!(
            (list.pop(), list.pop(), list.pop()),
            (Some(3), Some(2), None)
        );
    }
}
