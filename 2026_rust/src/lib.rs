use std::fs;

pub fn get_input(day: u32, test: bool) -> String {
    let input = fs::read_to_string(format!(
        "./day{day:02}/{}.txt",
        if test { "test" } else { "input" }
    ))
    .expect("couldn't read file");
    input
}

/// Binary Heap
/// Efficient sorted array
/// Implements a min-heap relative to the ordering induced by `cmp`
struct BinaryHeap<T: Copy + Ord> {
    data: Vec<T>,
    cmp: fn(T, T) -> bool,
}

impl<T: Copy + Ord> BinaryHeap<T> {
    fn new(cmp: fn(T, T) -> bool) -> Self {
        BinaryHeap {
            data: Vec::new(),
            cmp,
        }
    }
    fn min_heap() -> Self {
        BinaryHeap {
            data: Vec::new(),
            cmp: |x, y| x < y,
        }
    }
    fn max_heap() -> Self {
        BinaryHeap {
            data: Vec::new(),
            cmp: |x, y| x > y,
        }
    }
    fn insert(&mut self, x: T) -> () {
        self.data.push(x);
        self.bubble_up();
    }
    fn parent_id(&self, id: usize) -> usize {
        id.saturating_sub(1) / 2
    }
    fn bubble_up(&mut self) {
        let mut id = self.data.len() - 1;
        if id == 0 {
            return;
        }
        let mut parent_id = self.parent_id(id);
        while (self.cmp)(self.data[id], self.data[parent_id]) {
            self.swap(id, parent_id);
            id = parent_id;
            parent_id = self.parent_id(id);
        }
    }
    /// Returns the first element of the heap without popping it
    fn peek(&self) -> Option<&T> {
        self.data.get(0)
    }
    /// Pops the minimal element in the heap (None if empty)
    /// moves the last element in the array to the front, then heapifies
    fn pop(&mut self) -> Option<T> {
        if let Some(last) = self.data.pop() {
            if self.data.len() == 0 {
                return Some(last);
            }
            let res = self.data[0];
            self.data[0] = last;
            self.heapify();
            Some(res)
        } else {
            None
        }
    }
    fn heapify(&mut self) {
        if self.data.len() == 1 {
            return;
        }
        self.heapify_helper(0);
    }
    fn heapify_helper(&mut self, id: usize) {
        if self.data.len() <= id * 2 + 1 {
            // if empty or leaf
            return;
        }
        let lid = id * 2 + 1;
        let rid = lid + 1;
        let lchild = self.data[lid];

        if self.data.len() <= rid {
            // no right child
            if (self.cmp)(self.data[id], lchild) {
                return;
            }
            self.swap(id, lid);
            self.heapify_helper(lid);
        } else {
            let rchild = self.data[rid];
            // invariant satisfied
            if (self.cmp)(self.data[id], lchild) && (self.cmp)(self.data[id], rchild) {
                return;
            }
            // find swap node
            let next = if (self.cmp)(lchild, rchild) { lid } else { rid };
            self.swap(id, next);
            self.heapify_helper(next);
        }
    }
    fn swap(&mut self, id0: usize, id1: usize) {
        let tmp = self.data[id0];
        self.data[id0] = self.data[id1];
        self.data[id1] = tmp;
    }
    fn size(&self) -> usize {
        self.data.len()
    }
}

pub struct TopK<T: Copy + Ord> {
    k: usize,
    heap: BinaryHeap<T>,
    cmp: fn(T, T) -> bool,
}

impl<T: Copy + Ord> TopK<T> {
    pub fn new(k: usize, cmp: fn(T, T) -> bool) -> TopK<T> {
        Self {
            k,
            heap: BinaryHeap::new(cmp),
            cmp,
        }
    }
    pub fn push(&mut self, x: T) -> () {
        if self.k == 0 {
            return;
        }
        if self.heap.size() < self.k {
            self.heap.insert(x)
        } else if (self.cmp)(self.heap.data[0], x) {
            self.heap.pop();
            self.heap.insert(x);
        }
    }
    pub fn into_data(&mut self) -> Vec<T> {
        std::iter::from_fn(|| self.heap.pop()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_insert_test() {
        let mut h = BinaryHeap::new(|x, y| x < y);
        h.insert(3);
        h.insert(2);
        h.insert(1);

        assert_eq!(h.data, vec![1, 3, 2]);
    }

    #[test]
    fn ordering() {
        let mut h = BinaryHeap::min_heap();
        for x in [5, 1, 4, 2, 3] {
            h.insert(x);
        }
        dbg!(&h.data);
        let out: Vec<i32> = std::iter::from_fn(|| h.pop()).collect();
        assert_eq!(out, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn heap_pop_test() {
        let mut h = BinaryHeap::min_heap();
        h.insert(3);
        h.insert(2);
        h.insert(1);

        assert_eq!(h.pop().unwrap(), 1);
        assert_eq!(h.data, vec![2, 3]);
        h.pop();
        h.pop();
        assert_eq!(h.data, vec![]);
        assert_eq!(h.pop(), None);
    }

    #[test]
    fn max_heap_test() {
        let mut h = BinaryHeap::new(|x, y| x > y);
        h.insert(3);
        h.insert(2);
        h.insert(1);
        h.insert(4);
        h.insert(5);
        h.insert(5);

        let out: Vec<i32> = std::iter::from_fn(|| h.pop()).collect();
        assert_eq!(out, vec![5, 5, 4, 3, 2, 1]);
    }

    #[test]
    fn topk_test() {
        let k = 3;
        let mut topk = TopK::new(k, |x, y| x < y);
        topk.push(1);
        topk.push(3);
        topk.push(2);
        topk.push(1);
        topk.push(5);
        topk.push(4);

        assert_eq!(topk.into_data(), vec![3, 4, 5]);
    }

    #[test]
    fn topk_pairs() {
        let k = 3;

        let mut topk = TopK::new(k, |(_, x), (_, y)| x < y);
        topk.push(('a', 1));
        topk.push(('b', 3));
        topk.push(('c', 2));
        topk.push(('d', 1));
        topk.push(('e', 5));
        topk.push(('f', 4));

        assert_eq!(topk.into_data(), vec![('b', 3), ('f', 4), ('e', 5)]);
    }

    /// Pushes every item into a fresh TopK and drains it
    fn run_topk<T: Copy + Ord>(k: usize, cmp: fn(T, T) -> bool, items: &[T]) -> Vec<T> {
        let mut topk = TopK::new(k, cmp);
        for &x in items {
            topk.push(x);
        }
        topk.into_data()
    }

    #[test]
    fn topk_empty() {
        assert_eq!(run_topk::<i32>(3, |x, y| x < y, &[]), vec![]);
    }

    #[test]
    fn topk_zero_k() {
        assert_eq!(run_topk(0, |x, y| x < y, &[1, 2, 3]), vec![]);
    }

    #[test]
    fn topk_k_is_one() {
        assert_eq!(run_topk(1, |x, y| x < y, &[2, 7, 1, 5]), vec![7]);
    }

    #[test]
    fn topk_fewer_items_than_k() {
        assert_eq!(run_topk(5, |x, y| x < y, &[3, 1, 2]), vec![1, 2, 3]);
    }

    #[test]
    fn topk_keeps_duplicates() {
        assert_eq!(
            run_topk(3, |x, y| x < y, &[5, 1, 5, 2, 5, 4]),
            vec![5, 5, 5]
        );
    }

    #[test]
    fn topk_input_order_does_not_matter() {
        let ascending: Vec<i32> = (0..20).collect();
        let descending: Vec<i32> = (0..20).rev().collect();
        let expected = vec![16, 17, 18, 19];
        assert_eq!(run_topk(4, |x, y| x < y, &ascending), expected);
        assert_eq!(run_topk(4, |x, y| x < y, &descending), expected);
    }

    #[test]
    fn topk_into_data_drains() {
        let mut topk = TopK::new(2, |x, y| x < y);
        topk.push(1);
        topk.push(2);
        assert_eq!(topk.into_data(), vec![1, 2]);
        assert_eq!(topk.into_data(), vec![]);
        topk.push(3);
        assert_eq!(topk.into_data(), vec![3]);
    }

    /// With a reversed `cmp`, keeps the k smallest, largest first
    #[test]
    fn topk_reversed_cmp() {
        assert_eq!(run_topk(3, |x, y| y < x, &[5, 1, 4, 2, 3]), vec![3, 2, 1]);
    }

    /// `cmp` disagrees with the tuple's own `Ord`, and must win
    #[test]
    fn topk_cmp_overrides_ord() {
        let items = [('z', 1), ('y', 2), ('b', 3), ('a', 4)];
        assert_eq!(
            run_topk(2, |(_, x), (_, y)| x < y, &items),
            vec![('b', 3), ('a', 4)]
        );
    }

    /// Compares against sorting, on pseudo-random inputs of varying sizes
    #[test]
    fn topk_matches_sort() {
        let mut state: u32 = 1;
        for len in 0..60 {
            let items: Vec<u32> = (0..len)
                .map(|_| {
                    state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                    (state >> 16) % 100
                })
                .collect();
            let mut sorted = items.clone();
            sorted.sort();
            for k in 1..=len {
                assert_eq!(
                    run_topk(k, |x, y| x < y, &items),
                    sorted[len - k..],
                    "k = {k}, items = {items:?}"
                );
            }
        }
    }
}
