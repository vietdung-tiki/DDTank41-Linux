//! Bit-exact copies of the .NET runtime behaviour the game logic depends on:
//! `System.Random` with a seed, `Array.Sort`/`List<T>.Sort` (introsort, not stable) and the
//! iteration order of `Dictionary<K, V>` (freed slots are reused, last freed first).

/// `new System.Random(seed)`: the legacy subtractive generator (Net5CompatSeedImpl).
#[derive(Clone)]
pub struct NetRandom {
    inext: usize,
    inextp: usize,
    seed_array: [i32; 56],
}

const MBIG: i32 = i32::MAX;
const MSEED: i32 = 161_803_398;

impl NetRandom {
    pub fn new(seed: i32) -> Self {
        let mut a = [0i32; 56];
        let subtraction = if seed == i32::MIN { i32::MAX } else { seed.abs() };
        let mut mj = MSEED - subtraction;
        a[55] = mj;
        let mut mk = 1i32;
        let mut ii = 0usize;
        for _ in 1..55 {
            ii += 21;
            if ii >= 55 {
                ii -= 55;
            }
            a[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 {
                mk = mk.wrapping_add(MBIG);
            }
            mj = a[ii];
        }
        for _ in 1..5 {
            for i in 1..56 {
                let mut n = i + 30;
                if n >= 55 {
                    n -= 55;
                }
                a[i] = a[i].wrapping_sub(a[1 + n]);
                if a[i] < 0 {
                    a[i] = a[i].wrapping_add(MBIG);
                }
            }
        }
        NetRandom { inext: 0, inextp: 21, seed_array: a }
    }

    fn internal_sample(&mut self) -> i32 {
        let mut loc_inext = self.inext + 1;
        if loc_inext >= 56 {
            loc_inext = 1;
        }
        let mut loc_inextp = self.inextp + 1;
        if loc_inextp >= 56 {
            loc_inextp = 1;
        }
        let mut ret = self.seed_array[loc_inext].wrapping_sub(self.seed_array[loc_inextp]);
        if ret == MBIG {
            ret -= 1;
        }
        if ret < 0 {
            ret = ret.wrapping_add(MBIG);
        }
        self.seed_array[loc_inext] = ret;
        self.inext = loc_inext;
        self.inextp = loc_inextp;
        ret
    }

    fn sample(&mut self) -> f64 {
        self.internal_sample() as f64 * (1.0 / MBIG as f64)
    }

    fn sample_large_range(&mut self) -> f64 {
        let mut result = self.internal_sample();
        if self.internal_sample() % 2 == 0 {
            result = -result;
        }
        let mut d = result as f64;
        d += (i32::MAX - 1) as f64;
        d /= 2.0 * (i32::MAX as u32) as f64 - 1.0;
        d
    }

    /// `Next()`: 0 <= n < int.MaxValue.
    pub fn next(&mut self) -> i32 {
        self.internal_sample()
    }

    /// `Next(maxValue)`. Throws in .NET when maxValue < 0; here it panics the same way.
    pub fn next_max(&mut self, max: i32) -> i32 {
        assert!(max >= 0, "Random.Next: maxValue < 0");
        (self.sample() * max as f64) as i32
    }

    /// `Next(minValue, maxValue)`. Throws in .NET when min > max.
    pub fn next_range(&mut self, min: i32, max: i32) -> i32 {
        assert!(min <= max, "Random.Next: minValue > maxValue");
        let range = max as i64 - min as i64;
        if range <= i32::MAX as i64 {
            (self.sample() * range as f64) as i32 + min
        } else {
            ((self.sample_large_range() * range as f64) as i64 + min as i64) as i32
        }
    }

    pub fn next_double(&mut self) -> f64 {
        self.sample()
    }

    pub fn next_bytes(&mut self, buf: &mut [u8]) {
        for b in buf {
            *b = (self.internal_sample() % 256) as u8;
        }
    }
}

// ---------------------------------------------------------------------------------- sorting

const INTROSORT_SIZE_THRESHOLD: usize = 16;

/// `List<T>.Sort(Comparison<T>)` / `Array.Sort(T[], IComparer<T>)`: .NET's introsort
/// (ArraySortHelper<T>), so elements that compare equal end up in the same order as in .NET.
pub fn net_sort_by<T, F: FnMut(&T, &T) -> i32>(v: &mut [T], mut cmp: F) {
    if v.len() > 1 {
        let depth = 2 * (usize::BITS - 1 - v.len().leading_zeros() + 1) as usize;
        intro_sort(v, depth, &mut cmp);
    }
}

/// `List<T>.Sort()` with the default comparer of an ordered type (ints, strings compared ordinally).
pub fn net_sort<T: Ord>(v: &mut [T]) {
    net_sort_by(v, |a, b| a.cmp(b) as i32);
}

fn swap_if_greater<T, F: FnMut(&T, &T) -> i32>(v: &mut [T], i: usize, j: usize, cmp: &mut F) {
    if i != j && cmp(&v[i], &v[j]) > 0 {
        v.swap(i, j);
    }
}

fn intro_sort<T, F: FnMut(&T, &T) -> i32>(keys: &mut [T], mut depth: usize, cmp: &mut F) {
    let mut size = keys.len();
    while size > 1 {
        if size <= INTROSORT_SIZE_THRESHOLD {
            if size == 2 {
                swap_if_greater(keys, 0, 1, cmp);
                return;
            }
            if size == 3 {
                swap_if_greater(keys, 0, 1, cmp);
                swap_if_greater(keys, 0, 2, cmp);
                swap_if_greater(keys, 1, 2, cmp);
                return;
            }
            insertion_sort(&mut keys[..size], cmp);
            return;
        }
        if depth == 0 {
            heap_sort(&mut keys[..size], cmp);
            return;
        }
        depth -= 1;
        let p = pick_pivot_and_partition(&mut keys[..size], cmp);
        intro_sort(&mut keys[p + 1..size], depth, cmp);
        size = p;
    }
}

fn pick_pivot_and_partition<T, F: FnMut(&T, &T) -> i32>(keys: &mut [T], cmp: &mut F) -> usize {
    let hi = keys.len() - 1;
    let middle = hi >> 1;
    swap_if_greater(keys, 0, middle, cmp);
    swap_if_greater(keys, 0, hi, cmp);
    swap_if_greater(keys, middle, hi, cmp);
    // The pivot moves to hi - 1 and stays there during the partition.
    keys.swap(middle, hi - 1);
    let pivot = hi - 1;
    let mut left = 0usize;
    let mut right = hi - 1;
    while left < right {
        loop {
            left += 1;
            if cmp(&keys[left], &keys[pivot]) >= 0 {
                break;
            }
        }
        loop {
            right -= 1;
            if cmp(&keys[pivot], &keys[right]) >= 0 {
                break;
            }
        }
        if left >= right {
            break;
        }
        keys.swap(left, right);
    }
    if left != hi - 1 {
        keys.swap(left, hi - 1);
    }
    left
}

fn heap_sort<T, F: FnMut(&T, &T) -> i32>(keys: &mut [T], cmp: &mut F) {
    let n = keys.len();
    let mut i = n >> 1;
    while i >= 1 {
        down_heap(keys, i, n, cmp);
        i -= 1;
    }
    let mut i = n;
    while i > 1 {
        keys.swap(0, i - 1);
        down_heap(keys, 1, i - 1, cmp);
        i -= 1;
    }
}

fn down_heap<T, F: FnMut(&T, &T) -> i32>(keys: &mut [T], mut i: usize, n: usize, cmp: &mut F) {
    // .NET holds keys[i - 1] aside and shifts children up; swapping along the path is equivalent.
    while i <= n >> 1 {
        let mut child = 2 * i;
        if child < n && cmp(&keys[child - 1], &keys[child]) < 0 {
            child += 1;
        }
        if cmp(&keys[i - 1], &keys[child - 1]) >= 0 {
            break;
        }
        keys.swap(i - 1, child - 1);
        i = child;
    }
}

fn insertion_sort<T, F: FnMut(&T, &T) -> i32>(keys: &mut [T], cmp: &mut F) {
    for i in 0..keys.len() - 1 {
        // t = keys[i + 1] moves left past every element greater than it.
        let mut j = i as isize;
        while j >= 0 && cmp(&keys[j as usize + 1], &keys[j as usize]) < 0 {
            keys.swap(j as usize, j as usize + 1);
            j -= 1;
        }
    }
}

// ---------------------------------------------------------------------------------- Dictionary

/// `Dictionary<K, V>` with .NET's enumeration order: entries in slot order, where a removal frees
/// its slot and the next insertion takes the most recently freed one. Lookups are linear scans
/// (the battle's dictionaries hold a handful of entries).
#[derive(Clone, Debug)]
pub struct NetDict<K, V> {
    slots: Vec<Option<(K, V)>>,
    free: Vec<usize>,
}

impl<K, V> Default for NetDict<K, V> {
    fn default() -> Self {
        NetDict { slots: Vec::new(), free: Vec::new() }
    }
}

impl<K: PartialEq, V> NetDict<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn find(&self, k: &K) -> Option<usize> {
        self.slots.iter().position(|s| matches!(s, Some((key, _)) if key == k))
    }

    pub fn contains_key(&self, k: &K) -> bool {
        self.find(k).is_some()
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        self.find(k).and_then(|i| self.slots[i].as_ref().map(|(_, v)| v))
    }

    pub fn get_mut(&mut self, k: &K) -> Option<&mut V> {
        self.find(k).and_then(move |i| self.slots[i].as_mut().map(|(_, v)| v))
    }

    /// `dict[k] = v`: replaces in place when present.
    pub fn insert(&mut self, k: K, v: V) {
        if let Some(i) = self.find(&k) {
            self.slots[i] = Some((k, v));
        } else if let Some(i) = self.free.pop() {
            self.slots[i] = Some((k, v));
        } else {
            self.slots.push(Some((k, v)));
        }
    }

    /// `Add(k, v)`: false (an exception in .NET) when the key exists.
    pub fn try_add(&mut self, k: K, v: V) -> bool {
        if self.contains_key(&k) {
            return false;
        }
        self.insert(k, v);
        true
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        let i = self.find(k)?;
        let (_, v) = self.slots[i].take()?;
        self.free.push(i);
        Some(v)
    }

    pub fn clear(&mut self) {
        self.slots.clear();
        self.free.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().filter_map(|s| s.as_ref().map(|(k, v)| (k, v)))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.slots.iter_mut().filter_map(|s| s.as_mut().map(|(k, v)| (&*k, v)))
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dict_reuses_last_freed_slot() {
        let mut d = NetDict::new();
        for k in 1..=4 {
            d.insert(k, k * 10);
        }
        d.remove(&2);
        d.remove(&3);
        d.insert(5, 50);
        d.insert(6, 60);
        assert_eq!(d.keys().copied().collect::<Vec<_>>(), vec![1, 6, 5, 4]);
    }
}

// ---------------------------------------------------------------------------------- HashSet

/// `HashSet<T>` with .NET's enumeration order (same slot reuse as [`NetDict`]).
#[derive(Clone, Debug)]
pub struct NetSet<T>(NetDict<T, ()>);

impl<T> Default for NetSet<T> {
    fn default() -> Self {
        NetSet(NetDict::default())
    }
}

impl<T: PartialEq> NetSet<T> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn contains(&self, v: &T) -> bool {
        self.0.contains_key(v)
    }
    /// `Add`: false when already present.
    pub fn insert(&mut self, v: T) -> bool {
        self.0.try_add(v, ())
    }
    pub fn remove(&mut self, v: &T) -> bool {
        self.0.remove(v).is_some()
    }
    pub fn clear(&mut self) {
        self.0.clear()
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.keys()
    }
}
