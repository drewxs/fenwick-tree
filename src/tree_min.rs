pub struct FenwickTreeMin {
    pub bit: Vec<i32>,
    pub n: usize,
}

impl FenwickTreeMin {
    pub fn new(n: usize) -> Self {
        Self {
            bit: vec![i32::MAX; n],
            n,
        }
    }

    pub fn update(&mut self, mut i: usize, v: i32) {
        while i < self.n {
            self.bit[i] = self.bit[i].min(v);
            i = i | (i + 1);
        }
    }

    pub fn min(&self, mut i: i32) -> i32 {
        let mut res = i32::MAX;
        while i >= 0 {
            res = res.min(self.bit[i as usize]);
            i = (i & (i + 1)) - 1;
        }
        res
    }
}

impl From<&[i32]> for FenwickTreeMin {
    fn from(arr: &[i32]) -> Self {
        let mut tree = Self::new(arr.len());
        for (i, v) in arr.iter().enumerate() {
            tree.update(i, *v);
        }
        tree
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_min() {
        let mut ft = FenwickTreeMin::new(10);
        ft.update(3, 1);
        ft.update(5, 2);
        ft.update(7, 3);

        assert_eq!(ft.min(5), 1);
        assert_eq!(ft.min(7), 1);
    }
}
