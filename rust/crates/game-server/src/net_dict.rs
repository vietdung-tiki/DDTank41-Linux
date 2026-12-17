//! `Dictionary<int, V>` with .NET's enumeration order: a removed slot is reused (last freed
//! first) by the next Add, so iteration order matches C# after removes.

pub struct NetDict<V> {
    entries: Vec<Option<(i32, V)>>,
    free: Vec<usize>,
}

impl<V> Default for NetDict<V> {
    fn default() -> Self {
        NetDict { entries: Vec::new(), free: Vec::new() }
    }
}

impl<V> NetDict<V> {
    fn index(&self, k: i32) -> Option<usize> {
        self.entries.iter().position(|e| matches!(e, Some((key, _)) if *key == k))
    }

    pub fn contains(&self, k: i32) -> bool {
        self.index(k).is_some()
    }

    pub fn get(&self, k: i32) -> Option<&V> {
        self.index(k).and_then(|i| self.entries[i].as_ref().map(|e| &e.1))
    }

    pub fn get_mut(&mut self, k: i32) -> Option<&mut V> {
        self.index(k).and_then(|i| self.entries[i].as_mut().map(|e| &mut e.1))
    }

    /// false when the key exists (Dictionary.Add throws ArgumentException).
    pub fn add(&mut self, k: i32, v: V) -> bool {
        if self.contains(k) {
            return false;
        }
        match self.free.pop() {
            Some(i) => self.entries[i] = Some((k, v)),
            None => self.entries.push(Some((k, v))),
        }
        true
    }

    /// Dictionary.Remove: whether the key was there.
    pub fn remove(&mut self, k: i32) -> bool {
        match self.index(k) {
            Some(i) => {
                self.entries[i] = None;
                self.free.push(i);
                true
            }
            None => false,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &(i32, V)> {
        self.entries.iter().flatten()
    }

    pub fn len(&self) -> usize {
        self.entries.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_last_freed_slot() {
        let mut d = NetDict::default();
        for k in [1, 2, 3, 4] {
            assert!(d.add(k, ()));
        }
        assert!(d.remove(2));
        assert!(d.remove(3));
        assert!(!d.remove(3));
        assert!(d.add(5, ()));
        assert!(d.add(6, ()));
        assert!(!d.add(6, ()));
        let keys: Vec<i32> = d.iter().map(|e| e.0).collect();
        assert_eq!(keys, vec![1, 6, 5, 4]);
        assert_eq!(d.len(), 4);
    }
}
