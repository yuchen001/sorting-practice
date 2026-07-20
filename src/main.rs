mod sort;
use sort::Sort;

fn get_random_numbers(count: usize) -> Vec<i32> {
    use rand::distr::{Distribution, Uniform};
    let mut rng = rand::rng();
    let d = Uniform::new(1, 1000).unwrap();
    d.sample_iter(&mut rng).take(count).collect()
}

impl<T: Ord> Sort for [T] {
    fn insertion_sort(&mut self) {
        
    }

    fn bubble_sort(&mut self) {
        let length = self.len();
        for i in 0..length.saturating_sub(1) {
            for j in 0..length - 1 - i {
                if self[j] > self[j + 1] {
                    self.swap(j, j + 1);
                }
            }
        }
    }
}

fn main() {
    let mut a: Vec<i8>   = vec![5, 3, 8, 1, 9, 2];
    let mut b: Vec<i32>  = vec![300, -100, 0, 999, -500];
    let mut c: Vec<i64>  = vec![9_000_000_000, -1, 42, 0];
    let mut d: Vec<u8>   = vec![255, 0, 128, 64, 192];
    let mut e: Vec<u64>  = vec![u64::MAX, 1, 0, 999];
    let mut f: Vec<i128> = vec![i128::MIN, i128::MAX, 0, -1];

    a.bubble_sort(); println!("i8:   {:?}", a);
    b.bubble_sort(); println!("i32:  {:?}", b);
    c.bubble_sort(); println!("i64:  {:?}", c);
    d.bubble_sort(); println!("u8:   {:?}", d);
    e.bubble_sort(); println!("u64:  {:?}", e);
    f.bubble_sort(); println!("i128: {:?}", f);

    let mut v = get_random_numbers(10);
    println!("before: {:?}", v);
    v.bubble_sort();
    println!("after:  {:?}", v);
}
