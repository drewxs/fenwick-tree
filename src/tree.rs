pub struct FenwickTree {
    pub bit: Vec<i32>,
    pub n: usize,
}

impl FenwickTree {
    pub fn new(n: usize) -> Self {
        Self { bit: vec![0; n], n }
    }

    pub fn add(&mut self, mut i: usize, delta: i32) {
        while i < self.n {
            self.bit[i] += delta;
            i |= i + 1;
        }
    }

    pub fn sum(&self, mut i: i32) -> i32 {
        let mut res = 0;
        while i >= 0 {
            res += self.bit[i as usize];
            i = (i & (i + 1)) - 1;
        }
        res
    }

    pub fn sum_range(&self, l: i32, r: i32) -> i32 {
        self.sum(r) - self.sum(l - 1)
    }
}

impl From<&[i32]> for FenwickTree {
    fn from(arr: &[i32]) -> Self {
        let mut tree = Self::new(arr.len());
        for (i, v) in arr.iter().enumerate() {
            tree.add(i, *v);
        }
        tree
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree() {
        let mut ft = FenwickTree::new(10);
        ft.add(3, 1);
        ft.add(5, 2);
        ft.add(7, 3);

        assert_eq!(ft.sum(5), 3);
        assert_eq!(ft.sum(7), 6);
    }
}
