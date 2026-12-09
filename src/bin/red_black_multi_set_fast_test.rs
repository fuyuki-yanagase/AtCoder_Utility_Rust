#[cfg(test)]
use std::cmp::Ordering;
use std::hint::black_box;
use std::time::Instant;
use utility_rust::red_black_multi_set::OrdRBTreeMultiSet;
#[cfg(test)]
use utility_rust::red_black_multi_set::RBTreeMultiSet;
use utility_rust::red_black_multi_set_fast::OrdRBTreeMultiSetFast;
#[cfg(test)]
use utility_rust::red_black_multi_set_fast::RBTreeMultiSetFast;

fn example() {
    let mut tree = OrdRBTreeMultiSetFast::with_capacity(8);
    tree.add_count(5, 3);
    tree.add(2);
    tree.add(8);
    assert_eq!(tree.index_range_of(&5), Some((1, 4)));
    assert_eq!(tree.get_at(3), Some(&5));
    assert_eq!(tree.get_unique_at(2), Some(&8));
    assert!(tree.remove_count(&5, 2));
    assert_eq!(tree.range_keys(&2, &5), [&2, &5]);
    assert!(tree.remove_all(&5));
    let slots = tree.slot_count();
    tree.add(3);
    assert_eq!(tree.slot_count(), slots);
    println!("赤黒木 MultiSet 高速版の使用例: 成功");
}

#[derive(Clone, Copy)]
enum Op {
    Add(i64),
    Remove(i64),
    Range(i64),
    LowerBound(i64),
    At(usize),
}

fn next_random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

// 両バージョンを同じ型・操作列・容量で動かし、生成と入力の作成は計測外に置く。
macro_rules! measure {
    ($tree:ty, $initial:expr, $ops:expr) => {{
        let mut tree = <$tree>::with_capacity(160_000);
        for &key in $initial {
            tree.add(key);
        }
        let now = Instant::now();
        let mut checksum = 0_u64;
        for &op in black_box($ops) {
            let n = match op {
                Op::Add(x) => {
                    tree.add(x);
                    0
                }
                Op::Remove(x) => tree.remove(&x) as u64,
                Op::Range(x) => tree.index_range_of(&x).map_or(0, |(l, r)| (l + r) as u64),
                Op::LowerBound(x) => tree.lower_bound(&x).copied().unwrap_or(0) as u64,
                Op::At(i) => tree.get_at(i).copied().unwrap_or(0) as u64,
            };
            checksum = checksum.wrapping_add(n);
        }
        black_box(&tree);
        (now.elapsed(), checksum ^ tree.count() as u64)
    }};
}

fn benchmark() {
    let mut seed = 0x9824_6adc_1045_72cf;
    let initial: Vec<i64> = (0..80_000).map(|_| (next_random(&mut seed) % 150_000) as i64).collect();
    let ordered: Vec<_> = (0..120_000).map(Op::Add).chain((0..120_000).rev().map(Op::Remove)).collect();
    let mixed: Vec<_> = (0..350_000)
        .map(|_| {
            let x = (next_random(&mut seed) % 150_000) as i64;
            match next_random(&mut seed) % 5 {
                0 | 1 => Op::Add(x),
                2 => Op::Remove(x),
                3 => Op::At(x as usize),
                _ => Op::LowerBound(x),
            }
        })
        .collect();
    let bounds: Vec<_> = (0..350_000).map(|_| Op::Range((next_random(&mut seed) % 150_000) as i64)).collect();
    let lookup: Vec<_> = (0..350_000)
        .map(|i| {
            let x = (next_random(&mut seed) % 80_000) as i64;
            if i % 2 == 0 { Op::LowerBound(x) } else { Op::At(x as usize) }
        })
        .collect();

    for (label, start, ops) in [
        ("順序付き挿入と削除", &[][..], ordered.as_slice()),
        ("更新と検索の混在", initial.as_slice(), mixed.as_slice()),
        ("順位区間", initial.as_slice(), bounds.as_slice()),
        ("境界検索と順位取得", initial.as_slice(), lookup.as_slice()),
    ] {
        let mut before = Vec::new();
        let mut after = Vec::new();
        for trial in 0..6 {
            let a;
            let b;
            if trial % 2 == 0 {
                a = measure!(OrdRBTreeMultiSet<i64>, start, ops);
                b = measure!(OrdRBTreeMultiSetFast<i64>, start, ops);
            } else {
                b = measure!(OrdRBTreeMultiSetFast<i64>, start, ops);
                a = measure!(OrdRBTreeMultiSet<i64>, start, ops);
            }
            assert_eq!(a.1, b.1);
            if trial != 0 {
                before.push(a.0);
                after.push(b.0);
            }
        }
        before.sort_unstable();
        after.sort_unstable();
        let a = before[2].as_secs_f64() * 1000.0;
        let b = after[2].as_secs_f64() * 1000.0;
        println!(
            "{label} ({}操作) 既存 {a:.2} ms / 高速版 {b:.2} ms / {:.2} 倍",
            ops.len(),
            a / b
        );
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--bench") {
        benchmark();
    } else {
        example();
    }
}

#[test]
fn usage_example() {
    example();
}

#[test]
fn all_operations_match_existing_tree() {
    fn exercise(compare: impl Fn(&i64, &i64) -> Ordering + Copy) {
        let mut old = RBTreeMultiSet::with_capacity_and_compare(12, compare);
        let mut fast = RBTreeMultiSetFast::with_capacity_and_compare(12, compare);
        let mut seed = 91;
        for i in 0..18_000 {
            let x = (next_random(&mut seed) % 145) as i64 - 70;
            let n = (next_random(&mut seed) % 6) as usize;
            match next_random(&mut seed) % 7 {
                0 => {
                    old.add(x);
                    fast.add(x);
                }
                1 | 2 => {
                    old.add_count(x, n);
                    fast.add_count(x, n);
                }
                3 => assert_eq!(fast.remove(&x), old.remove(&x)),
                4 => assert_eq!(fast.remove_count(&x, n), old.remove_count(&x, n)),
                5 => assert_eq!(fast.remove_all(&x), old.remove_all(&x)),
                _ if i % 19 == 0 => {
                    old.clear();
                    fast.clear();
                }
                _ => {}
            }
            assert_eq!(fast.count(), old.count());
            assert_eq!(fast.unique_count(), old.unique_count());
            assert_eq!(fast.unique_count_by_tree(), old.unique_count_by_tree());
            assert_eq!(fast.is_empty(), old.is_empty());
            assert_eq!(fast.slot_count(), old.slot_count());
            assert_eq!(fast.used_slot_count(), old.used_slot_count());
            assert_eq!(fast.free_slot_count(), old.free_slot_count());
            assert_eq!(fast.first(), old.first());
            assert_eq!(fast.last(), old.last());
            assert_eq!(fast.first_count(), old.first_count());
            assert_eq!(fast.last_count(), old.last_count());
            assert_eq!(fast.get_at(n), old.get_at(n));
            assert_eq!(fast.get_unique_at(n), old.get_unique_at(n));
            assert_eq!(fast.get(&x), old.get(&x));
            assert_eq!(fast.contains(&x), old.contains(&x));
            assert_eq!(fast.count_of(&x), old.count_of(&x));
            assert_eq!(fast.lower_bound(&x), old.lower_bound(&x));
            assert_eq!(fast.upper_bound(&x), old.upper_bound(&x));
            assert_eq!(fast.less_than_max(&x), old.less_than_max(&x));
            assert_eq!(fast.less_than_or_equal_max(&x), old.less_than_or_equal_max(&x));
            assert_eq!(fast.count_less_than(&x), old.count_less_than(&x));
            assert_eq!(fast.count_less_than_or_equal(&x), old.count_less_than_or_equal(&x));
            assert_eq!(fast.count_unique_less_than(&x), old.count_unique_less_than(&x));
            assert_eq!(
                fast.count_unique_less_than_or_equal(&x),
                old.count_unique_less_than_or_equal(&x)
            );
            assert_eq!(fast.index_of(&x), old.index_of(&x));
            assert_eq!(fast.unique_index_of(&x), old.unique_index_of(&x));
            assert_eq!(fast.index_range_of(&x), old.index_range_of(&x));
            if i % 19 == 0 {
                assert_eq!(fast.keys(), old.keys());
                assert_eq!(fast.unique_keys(), old.unique_keys());
                assert_eq!(fast.range_keys(&x, &0), old.range_keys(&x, &0));
                assert_eq!(fast.range_unique_keys(&0, &x), old.range_unique_keys(&0, &x));
            }
        }
        let capacity = fast.capacity();
        fast.reserve_slots(capacity + 1);
        assert!(fast.capacity() >= fast.slot_count() + capacity + 1);
        fast.clear();
        assert_eq!(fast.slot_count(), 0);
        assert!(fast.capacity() > capacity);
    }
    exercise(i64::cmp);
    exercise(|left, right| right.cmp(left));
    exercise(|left, right| left.abs().cmp(&right.abs()));
}

#[test]
fn keeps_original_key_and_drops_removed_keys_once() {
    use std::cell::Cell;
    struct Key<'a> {
        n: i64,
        tag: i64,
        drops: &'a Cell<usize>,
    }
    impl Drop for Key<'_> {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }
    let drops = Cell::new(0);
    let key = |n, tag| Key {
        n,
        tag,
        drops: &drops,
    };
    {
        let mut tree = RBTreeMultiSetFast::with_compare(|a: &Key, b: &Key| a.n.cmp(&b.n));
        tree.add(key(10, 100));
        tree.add(key(10, 200));
        assert_eq!(drops.get(), 1);
        assert_eq!(tree.first().unwrap().tag, 100);
        let probe = key(10, 300);
        assert!(tree.remove_all(&probe));
        assert_eq!(drops.get(), 2);
        tree.add(key(3, 400));
        tree.add(key(4, 500));
        tree.clear();
        assert_eq!(drops.get(), 4);
        tree.add(key(5, 600));
    }
    assert_eq!(drops.get(), 6);
}

#[test]
fn preserves_large_counts_through_rotations_and_deletion() {
    let mut tree = OrdRBTreeMultiSetFast::default();
    for n in 0..64 {
        tree.add(n);
    }
    tree.add_count(63, usize::MAX - 64);
    assert_eq!(tree.count(), usize::MAX);
    assert!(tree.remove_all(&31));
    assert_eq!(tree.count(), usize::MAX - 1);
    assert_eq!(tree.index_range_of(&63), Some((62, usize::MAX - 1)));
    assert_eq!(tree.get_at(usize::MAX - 2), Some(&63));
}

#[test]
fn a_panicking_drop_leaves_slots_reusable() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    struct Key(i32, bool);
    impl Drop for Key {
        fn drop(&mut self) {
            assert!(!self.1, "Drop のテスト用パニック");
        }
    }

    let mut tree = RBTreeMultiSetFast::with_compare(|a: &Key, b: &Key| a.0.cmp(&b.0));
    tree.add(Key(1, true));
    tree.add(Key(2, true));
    assert!(catch_unwind(AssertUnwindSafe(|| tree.remove_all(&Key(1, false)))).is_err());
    assert_eq!((tree.count(), tree.slot_count(), tree.free_slot_count()), (1, 2, 1));
    tree.add(Key(3, false));
    assert_eq!((tree.count(), tree.slot_count(), tree.free_slot_count()), (2, 2, 0));

    assert!(catch_unwind(AssertUnwindSafe(|| tree.clear())).is_err());
    assert_eq!((tree.count(), tree.slot_count(), tree.free_slot_count()), (0, 0, 0));
    tree.add(Key(4, false));
    assert_eq!(tree.first().map(|key| key.0), Some(4));
}
