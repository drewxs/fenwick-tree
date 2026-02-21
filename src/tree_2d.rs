pub struct FenwickTree2d {
    pub bit: Vec<Vec<i32>>,
    pub n: usize,
    pub m: usize,
}

impl FenwickTree2d {
    pub fn new(n: usize, m: usize) -> Self {
        Self {
            bit: vec![vec![0; m + 1]; n + 1],
            n,
            m,
        }
    }

    pub fn add(&mut self, mut i: usize, mut j: usize, delta: i32) {
        i += 1;
        j += 1;
        while i <= self.n {
            let mut jj = j;
            while jj <= self.m {
                self.bit[i][jj] += delta;
                jj += jj & (!jj + 1);
            }
            i += i & (!i + 1);
        }
    }

    pub fn sum(&self, mut i: usize, mut j: usize) -> i32 {
        i += 1;
        j += 1;
        let mut res = 0;
        while i > 0 {
            let mut jj = j;
            while jj > 0 {
                res += self.bit[i][jj];
                jj &= jj - 1;
            }
            i &= i - 1;
        }
        res
    }
}

impl From<&[&[i32]]> for FenwickTree2d {
    fn from(arr: &[&[i32]]) -> Self {
        let mut tree = Self::new(arr.len(), arr[0].len());
        for (i, row) in arr.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                tree.add(i, j, *v);
            }
        }
        tree
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_2d() {
        let mut ft = FenwickTree2d::new(10, 10);
        ft.add(3, 3, 1);
        ft.add(5, 5, 2);
        ft.add(7, 7, 3);

        assert_eq!(ft.sum(5, 5), 3);
        assert_eq!(ft.sum(7, 7), 6);
    }
}
