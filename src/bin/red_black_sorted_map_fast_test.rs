use std::hint::black_box;
use std::time::Instant;
use utility_rust::red_black_sorted_map::OrdRBTreeMap;
use utility_rust::red_black_sorted_map_fast::OrdRBTreeMapFast;

fn example() {
    let mut map = OrdRBTreeMapFast::new();
    assert!(map.add(3, 10));
    assert_eq!(map.insert(3, 20), Some(10));
    *map.get_or_insert(2, 0) += 1;
    assert_eq!(map.get_at(0), Some((&2, &1)));
    assert_eq!(map.range_items(&2, &3), [(&2, &1), (&3, &20)]);
    println!("赤黒木 SortedMap 高速版の使用例: 成功");
}

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[derive(Clone, Copy)]
enum Op {
    Insert(i64),
    Remove(i64),
    Get(i64),
    At(usize),
    Entry(i64),
}

macro_rules! measure {
    ($map:ty, $initial:expr, $ops:expr) => {{
        let mut map = <$map>::with_capacity(160_000);
        for &key in $initial {
            map.insert(key, key);
        }
        let start = Instant::now();
        let mut checksum = 0_u64;
        for &op in black_box($ops) {
            let value = match op {
                Op::Insert(x) => map.insert(x, x).unwrap_or(0),
                Op::Remove(x) => i64::from(map.remove(&x)),
                Op::Get(x) => map.get(&x).copied().unwrap_or(0),
                Op::At(i) => map.value_at(i).copied().unwrap_or(0),
                Op::Entry(x) => {
                    let value = map.get_or_insert(x, 0);
                    *value += 1;
                    *value
                }
            };
            checksum = checksum.wrapping_add(value as u64);
        }
        black_box(&map);
        (start.elapsed(), checksum ^ map.count() as u64)
    }};
}

fn benchmark() {
    let mut state = 0x19cb_a38c_6302_78b3;
    let initial: Vec<i64> = (0..80_000).map(|i| i * 2).collect();
    let ordered: Vec<_> = (0..120_000).map(Op::Insert).chain((0..120_000).rev().map(Op::Remove)).collect();
    let mixed: Vec<_> = (0..350_000)
        .map(|_| {
            let x = (random(&mut state) % 160_000) as i64;
            match random(&mut state) % 5 {
                0 => Op::Insert(x),
                1 => Op::Entry(x),
                2 => Op::Remove(x),
                3 => Op::Get(x),
                _ => Op::At(x as usize),
            }
        })
        .collect();
    let existing: Vec<_> = (0..350_000).map(|_| Op::Entry((random(&mut state) % 80_000 * 2) as i64)).collect();
    let lookups: Vec<_> = (0..350_000)
        .map(|i| {
            let x = random(&mut state) % 80_000;
            if i % 2 == 0 { Op::Get(x as i64 * 2) } else { Op::At(x as usize) }
        })
        .collect();
    for (name, start, ops) in [
        ("順序付き挿入・削除", &[][..], ordered.as_slice()),
        ("更新と検索の混在", initial.as_slice(), mixed.as_slice()),
        ("既存値の可変参照", initial.as_slice(), existing.as_slice()),
        ("キー検索と順位取得", initial.as_slice(), lookups.as_slice()),
    ] {
        let (mut before, mut after) = (Vec::new(), Vec::new());
        for trial in 0..6 {
            let (a, b) = if trial % 2 == 0 {
                (
                    measure!(OrdRBTreeMap<i64, i64>, start, ops),
                    measure!(OrdRBTreeMapFast<i64, i64>, start, ops),
                )
            } else {
                let b = measure!(OrdRBTreeMapFast<i64, i64>, start, ops);
                (measure!(OrdRBTreeMap<i64, i64>, start, ops), b)
            };
            assert_eq!(a.1, b.1);
            if trial > 0 {
                before.push(a.0);
                after.push(b.0);
            }
        }
        before.sort_unstable();
        after.sort_unstable();
        let a = before[2].as_secs_f64() * 1000.0;
        let b = after[2].as_secs_f64() * 1000.0;
        println!("{name} ({}操作) 既存 {a:.2} ms / 高速版 {b:.2} ms / {:.2} 倍", ops.len(), a / b);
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
fn matches_existing_map_with_custom_orderings() {
    use std::cmp::Ordering;
    use utility_rust::red_black_sorted_map::RBTreeSortedDictionary;
    use utility_rust::red_black_sorted_map_fast::RBTreeSortedDictionaryFast;

    fn exercise(compare: impl Fn(&i64, &i64) -> Ordering + Copy) {
        let mut old = RBTreeSortedDictionary::with_capacity_and_compare(10, compare);
        let mut fast = RBTreeSortedDictionaryFast::with_capacity_and_compare(10, compare);
        assert!(fast.capacity() >= 10);
        let mut seed = 123456;
        for step in 0..18_000 {
            let key = (random(&mut seed) % 121) as i64 - 60;
            let value = step as i64;
            match random(&mut seed) % 8 {
                0 => assert_eq!(fast.add(key, value), old.add(key, value)),
                1 => assert_eq!(fast.insert(key, value), old.insert(key, value)),
                2 => assert_eq!(fast.set(&key, value), old.set(&key, value)),
                3 => assert_eq!(fast.remove(&key), old.remove(&key)),
                4 => {
                    *fast.get_or_insert(key, value) += 1;
                    *old.get_or_insert(key, value) += 1;
                }
                5 => {
                    let present = old.contains_key(&key);
                    *fast.get_or_insert_with(key, || {
                        assert!(!present);
                        value
                    }) -= 1;
                    *old.get_or_insert_with(key, || value) -= 1;
                }
                6 => {
                    if let Some(value) = fast.get_mut(&key) {
                        *value ^= 42;
                    }
                    if let Some(value) = old.get_mut(&key) {
                        *value ^= 42;
                    }
                }
                _ if step % 127 == 0 => {
                    fast.clear();
                    old.clear();
                }
                _ => {}
            }
            macro_rules! compare {
                ($($method:ident($($arg:expr),*)),+ $(,)?) => {
                    $(assert_eq!(fast.$method($($arg),*), old.$method($($arg),*), "{} at step {step}", stringify!($method));)+
                };
            }
            let rank = (key + 60) as usize;
            compare!(
                count(),
                count_by_tree(),
                is_empty(),
                slot_count(),
                used_slot_count(),
                free_slot_count(),
                first_key(),
                last_key(),
                first_key_value(),
                last_key_value(),
                contains_key(&key),
                get(&key),
                get_key_value(&key),
                get_at(rank),
                key_at(rank),
                value_at(rank),
                lower_bound_key(&key),
                lower_bound_key_value(&key),
                upper_bound_key(&key),
                upper_bound_key_value(&key),
                less_than_max_key(&key),
                less_than_max_key_value(&key),
                less_than_or_equal_max_key(&key),
                less_than_or_equal_max_key_value(&key),
                count_less_than(&key),
                count_less_than_or_equal(&key),
                index_of(&key),
            );
            if step % 41 == 0 {
                compare!(
                    keys(),
                    values(),
                    items(),
                    range_keys(&key, &0),
                    range_values(&0, &key),
                    range_items(&key, &0)
                );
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
    exercise(|a, b| b.cmp(a));
    exercise(|a, b| a.abs().cmp(&b.abs()));
}

#[test]
fn non_copy_values_and_panicking_factory() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let mut map = OrdRBTreeMapFast::new();
    map.insert("first".to_owned(), Box::new(1));
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            map.get_or_insert_with("second".to_owned(), || panic!("初期化のテスト"));
        }))
        .is_err()
    );
    assert_eq!((map.count(), map.slot_count()), (1, 1));
    assert_eq!(**map.get_or_insert_with("first".to_owned(), || panic!("既存値が使われる")), 1);
    assert_eq!(map.insert("first".to_owned(), Box::new(2)), Some(Box::new(1)));
    assert!(map.remove(&"first".to_owned()));
    assert!(map.add("third".to_owned(), Box::new(3)));
    assert_eq!(map.slot_count(), 1);
}
