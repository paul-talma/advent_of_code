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
struct BinaryHeap {
    data: Vec<i32>,
    cmp: fn(i32, i32) -> bool,
}

impl BinaryHeap {
    fn new(cmp: fn(i32, i32) -> bool) -> Self {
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
    fn insert(&mut self, x: i32) -> () {
        self.data.push(x);
        self.bubble_up();
    }
    fn bubble_up(&mut self) {
        let mut id = self.data.len() - 1;
        if id == 0 {
            return;
        }
        let mut parent_id = (id - 1) / 2;
        while (self.cmp)(self.data[id], self.data[parent_id]) {
            self.swap(id, parent_id);
            id = parent_id;
            parent_id = id / 2;
        }
    }
    /// Returns the first element of the heap without popping it
    fn peek(&self) -> Option<&i32> {
        self.data.get(0)
    }
    /// Pops the minimal element in the heap (None if empty)
    /// moves the last element in the array to the front, then heapifies
    fn pop(&mut self) -> Option<i32> {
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
            dbg!(&self.data);
            dbg!(next);
            self.swap(id, next);
            dbg!(&self.data);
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

pub struct TopK {
    k: usize,
    heap: BinaryHeap,
}

impl TopK {
    fn new(k: usize) -> TopK {
        Self {
            k,
            heap: BinaryHeap::min_heap(),
        }
    }
    fn push(&mut self, x: i32) -> () {
        if self.heap.size() < self.k {
            self.heap.insert(x)
        } else if self.heap.data[0] < x {
            self.heap.pop();
            self.heap.insert(x);
        }
    }
    fn into_data(&mut self) -> Vec<i32> {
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
        let mut topk = TopK::new(k);
        topk.push(1);
        topk.push(3);
        topk.push(2);
        topk.push(1);
        topk.push(5);
        topk.push(4);

        assert_eq!(topk.into_data(), vec![3, 4, 5]);
    }
}
