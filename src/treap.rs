// Treap
#![allow(non_snake_case)]
#![allow(unused)]
#![allow(clippy::bool_comparison)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::doc_lazy_continuation)]
#![allow(clippy::items_after_test_module)]
#![allow(clippy::needless_late_init)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::needless_return)]
#![allow(clippy::new_without_default)]
#![allow(clippy::only_used_in_recursion)]
#![allow(clippy::ptr_arg)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::type_complexity)]
#![allow(clippy::unnecessary_sort_by)]
#![allow(clippy::wrong_self_convention)]
#![allow(clippy::zero_repeat_side_effects)]

use num_complex::*;
use num_rational::*;
use std::cmp;
use std::cmp::*;
use std::collections::*;
use std::f64::consts::*;
use std::fmt;
use std::fmt::{Debug, Display};
use std::io::{self, BufWriter, Read, Write};
use std::iter::*;
use std::marker::*;
use std::mem::*;
use std::ops::*;
use std::str::FromStr;

// 1行でのbreak, continue, return
macro_rules! breakif {
    ($c:expr) => {
        if $c {
            break;
        }
    };
    ($c:expr, $l:lifetime) => {
        if $c {
            break $l;
        }
    };
}
macro_rules! continueif {
    ($c:expr) => {
        if $c {
            continue;
        }
    };
    ($c:expr, $l:lifetime) => {
        if $c {
            continue $l;
        }
    };
}
macro_rules! returnif {
    ($c:expr) => {
        if $c {
            return;
        }
    };
    ($c:expr, $v:expr) => {
        if $c {
            return $v;
        }
    };
}

const M107: i64 = 1000000007_i64;
const M998: i64 = 998244353_i64;
const L108: i64 = 100_000_000_i64;
const I108: i32 = 100_000_000_i32;
const L1018: i64 = 1_000_000_000_000_000_000_i64;
const IINF: i32 = (1_i32 << 29) - 1;
const LINF: i64 = (1_i64 << 61) - 1;
const UINF: usize = (1_usize << 61) - 1;
const KINBO4: [(usize, usize); 4] = [(!0, 0), (0, 1), (1, 0), (0, !0)];
const KINBO8: [(usize, usize); 8] = [(!0, 0), (!0, 1), (0, 1), (1, 1), (1, 0), (1, !0), (0, !0), (!0, !0)];

// 1回の呼び出しにつき1回だけバッファを借り、処理は既存の実装に任せる。
// 型引数や定数引数がある場合は、メソッド名の後ろの [ ] に書く。
macro_rules! global_io_methods {
    ($storage:ident; $(
        fn $method:ident $([ $($generic:tt)* ])?
            ($($arg:ident: $arg_type:ty),*) $(-> $result:ty)?;
    )*) => {
        $(
            #[inline]
            pub fn $method $(< $($generic)* >)? (&self $(, $arg: $arg_type)*) $(-> $result)? {
                $storage.with_borrow_mut(|buffer| buffer.$method($($arg),*))
            }
        )*
    };
}

// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
//
//                                        Treap
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/9a4fd5b0ec3e19b5/src/treap.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/621a88eeea77c8d8aaccdb3bafe1e99b3dec5d1c/src/treap.rs

/// Treapのpriorityを作るための乱数生成器
/// priorityが十分にバラければTreapの高さの期待値はO(logN)
#[derive(Clone, Copy)]
struct TreapRandom {
    seed: u64,
} // end of struct

impl TreapRandom {
    /// 初期seedを指定して構築
    #[inline(always)]
    fn new(seed: u64) -> Self {
        return Self {
            seed,
        };
    } // end of constructor

    /// splitmix64風の乱数の値を返す
    /// 返り値が大きいほどTreapの上にくるMaxHeap
    /// https://www.hanachiru-blog.com/entry/2023/08/25/120000
    #[inline(always)]
    fn next_u64(&mut self) -> u64 {
        self.seed = self.seed.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        return z ^ (z >> 31);
    } // end of method
} // end of impl TreapRandom

// ======================================================================================
//
//                           1. ソート済み MultiSet Treap
//
// ======================================================================================

/// 標準の Ord 比較を使う Treap MultiSet
/// C++のmultisetに個数取得とk番目取得を足したような用途で
pub type OrdTreapMultiSet<T> = TreapMultiSet<T, fn(&T, &T) -> Ordering>;

/// ソート済みMultiSet用のノード
/// 同じkeyはnode_countにまとめる
struct TreapSetNode<T> {
    /// 比較対象となるkey
    key: T,

    /// このキーが何個あるか？
    node_count: usize,

    /// このノードを根とする部分木の要素数, 重複もカウント
    subtree_size: usize,

    /// このノードを根とする部分木にあるユニークキー数
    unique_size: usize,

    /// Heap条件を保つための優先度, 乱数
    priority: u64,

    /// 左部分木, キー順で自分より小さいやつ
    left: Option<Box<TreapSetNode<T>>>,

    /// 右部分木, キー順で自分より大きいやつ
    right: Option<Box<TreapSetNode<T>>>,
} // end of struct

impl<T> TreapSetNode<T> {
    /// 新しいノードを作る
    #[inline(always)]
    fn new(key: T, count: usize, priority: u64) -> Self {
        return Self {
            key,
            node_count: count,
            subtree_size: count,
            unique_size: 1,
            priority,
            left: None,
            right: None,
        };
    } // end of constructor
} // end of impl TreapSetNode<T>

/// 重複可能なソート済みTreap
///
///  - 追加, 削除, 検索 : 期待 O(logN)
///  - lower_bound, upper_bound : 期待 O(logN)
///  - ソート順でk番目取得 : 期待 O(logN)
///  - key未満の個数取得 : 期待 O(logN)
pub struct TreapMultiSet<T, F>
where
    F: Fn(&T, &T) -> Ordering,
{
    /// treapの根
    root: Option<Box<TreapSetNode<T>>>,

    /// 異なるキーの個数
    unique_count: usize,

    /// 比較関数
    compare: F,

    /// priority生成用の乱数
    random: TreapRandom,
} // end of struct TreapMultiSet

impl<T, F> TreapMultiSet<T, F>
where
    F: Fn(&T, &T) -> Ordering,
{
    // ======================================================================================
    //                                   構築と基本参照
    // ======================================================================================

    /// 比較関数を指定して空のTreapを作成
    #[inline(always)]
    pub fn with_compare(compare: F) -> Self {
        return Self {
            root: None,
            unique_count: 0,
            compare,
            random: TreapRandom::new(0x123456789ABCDEF0),
        };
    } // end of constructor

    /// 比較関数とseedを指定して空のTreapを作成
    #[inline(always)]
    pub fn with_compare_and_seed(compare: F, seed: u64) -> Self {
        return Self {
            root: None,
            unique_count: 0,
            compare,
            random: TreapRandom::new(seed),
        };
    } // end of constructor

    /// 重複込みの総要素数
    #[inline(always)]
    pub fn count(&self) -> usize {
        return Self::size_of(&self.root);
    } // end of method

    /// 異なるキーの個数
    #[inline(always)]
    pub fn unique_count(&self) -> usize {
        return self.unique_count;
    } // end of method

    /// rootに保存されたunique_sizeからユニークキー数を返す
    #[inline(always)]
    pub fn unique_count_by_tree(&self) -> usize {
        return Self::unique_size_of(&self.root);
    } // end of method

    /// 空？
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.root.is_none();
    } // end of method

    /// 最小キーを返す
    #[inline(always)]
    pub fn first(&self) -> Option<&T> {
        let mut current = self.root.as_ref();
        while let Some(node) = current {
            if node.left.is_none() {
                return Some(&node.key);
            }
            current = node.left.as_ref();
        }
        return None;
    } // end of method

    /// 最大キーを返す
    #[inline(always)]
    pub fn last(&self) -> Option<&T> {
        let mut current = self.root.as_ref();
        while let Some(node) = current {
            if node.right.is_none() {
                return Some(&node.key);
            }
            current = node.right.as_ref();
        }
        return None;
    } // end of method

    /// 最小キーの個数
    #[inline(always)]
    pub fn first_count(&self) -> usize {
        let Some(key) = self.first() else {
            return 0;
        };
        return self.count_of(key);
    } // end of method

    /// 最大キーの個数
    #[inline(always)]
    pub fn last_count(&self) -> usize {
        let Some(key) = self.last() else {
            return 0;
        };
        return self.count_of(key);
    } // end of method

    // ======================================================================================
    //                                      更新操作
    // ======================================================================================

    /// キーを1個追加します
    #[inline(always)]
    pub fn add(&mut self, key: T) {
        self.add_count(key, 1);
    } // end of method

    /// キーをcount個追加
    pub fn add_count(&mut self, key: T, count: usize) {
        if count == 0 {
            return;
        }

        let priority: u64 = self.random.next_u64();
        let mut inserted_new_key: bool = false;
        self.root = Self::insert_node(self.root.take(), key, count, priority, &self.compare, &mut inserted_new_key);

        if inserted_new_key {
            self.unique_count += 1;
        }
    } // end of method

    /// キーをcount個削除する, countが現在個数以上ならノードを削除
    #[inline(always)]
    pub fn remove_count(&mut self, key: &T, count: usize) -> bool {
        if count == 0 {
            return false;
        }

        let mut removed = false;
        let mut removed_unique = false;
        self.root = Self::remove_node(self.root.take(), key, count, &self.compare, &mut removed, &mut removed_unique);
        if removed_unique {
            self.unique_count -= 1;
        }
        return removed;
    } // end of method

    /// キーを1個削除
    #[inline(always)]
    pub fn remove(&mut self, key: &T) -> bool {
        return self.remove_count(key, 1);
    } // end of method

    /// キーを全て削除する
    #[inline(always)]
    pub fn remove_all(&mut self, key: &T) -> bool {
        let mut removed = false;
        let mut removed_unique = false;
        self.root = Self::remove_all_node(self.root.take(), key, &self.compare, &mut removed, &mut removed_unique);

        if removed_unique {
            self.unique_count -= 1;
        }
        return removed;
    } // end of method

    /// 木を空に
    #[inline(always)]
    pub fn clear(&mut self) {
        self.root = None;
        self.unique_count = 0;
    } // end of method

    // ======================================================================================
    //                                      検索操作
    // ======================================================================================

    /// キーが存在するか
    #[inline(always)]
    pub fn contains(&self, key: &T) -> bool {
        return self.get(key).is_some();
    } // end of method

    /// キーの個数を返す
    #[inline(always)]
    pub fn count_of(&self, key: &T) -> usize {
        let mut current = self.root.as_ref();
        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => current = node.left.as_ref(),
                Ordering::Greater => current = node.right.as_ref(),
                Ordering::Equal => return node.node_count,
            }
        }
        return 0;
    } // end of method

    /// キーが存在するなら, 木の中に保存されているキーへの参照を返す
    #[inline(always)]
    pub fn get(&self, key: &T) -> Option<&T> {
        let mut current = self.root.as_ref();
        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => current = node.left.as_ref(),
                Ordering::Greater => current = node.right.as_ref(),
                Ordering::Equal => return Some(&node.key),
            }
        }
        return None;
    } // end of method

    /// 0-indexedで, 重複込みのindex番目のキーを返す
    #[inline(always)]
    pub fn get_at(&self, mut index: usize) -> Option<&T> {
        if self.count() <= index {
            return None;
        }

        let mut current = self.root.as_ref();
        while let Some(node) = current {
            // 左にある？
            let left_size = Self::size_of(&node.left);
            if index < left_size {
                current = node.left.as_ref();
                continue;
            }

            // 自分の範囲？
            index -= left_size;
            if index < node.node_count {
                return Some(&node.key);
            }

            // なければ右だね
            index -= node.node_count;
            current = node.right.as_ref();
        }
        return None;
    } // end of method

    /// 0-indexedで, ユニークキーとしてindex番目のキーを返す
    #[inline(always)]
    pub fn get_unique_at(&self, mut index: usize) -> Option<&T> {
        if self.unique_count <= index {
            return None;
        }

        let mut current = self.root.as_ref();
        while let Some(node) = current {
            let left_unique_size = Self::unique_size_of(&node.left);
            if index < left_unique_size {
                current = node.left.as_ref();
                continue;
            }

            index -= left_unique_size;
            if index == 0 {
                return Some(&node.key);
            }

            index -= 1;
            current = node.right.as_ref();
        }
        return None;
    } // end of 

    /// key以上の最小のキーを返す
    #[inline(always)]
    pub fn lower_bound(&self, key: &T) -> Option<&T> {
        let mut current = self.root.as_ref();
        let mut answer = None;

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less | Ordering::Equal => {
                    answer = Some(&node.key);
                    current = node.left.as_ref();
                }
                Ordering::Greater => {
                    current = node.right.as_ref();
                }
            }
        }
        return answer;
    } // end of method

    /// keyより大きい最小キーを返す
    #[inline(always)]
    pub fn upper_bound(&self, key: &T) -> Option<&T> {
        let mut current = self.root.as_ref();
        let mut answer = None;

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => {
                    answer = Some(&node.key);
                    current = node.left.as_ref();
                }
                Ordering::Equal | Ordering::Greater => {
                    current = node.right.as_ref();
                }
            }
        }
        return answer;
    } // end of method

    /// key未満の最大のキーを返す
    #[inline(always)]
    pub fn less_than_max(&self, key: &T) -> Option<&T> {
        let mut current = self.root.as_ref();
        let mut answer = None;

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less | Ordering::Equal => {
                    current = node.left.as_ref();
                }
                Ordering::Greater => {
                    answer = Some(&node.key);
                    current = node.right.as_ref();
                }
            }
        }
        return answer;
    } // end of method

    /// key以下の最大のキーを返す
    #[inline(always)]
    pub fn less_than_or_equal_max(&self, key: &T) -> Option<&T> {
        let mut current = self.root.as_ref();
        let mut answer = None;

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => {
                    current = node.left.as_ref();
                }
                Ordering::Equal | Ordering::Greater => {
                    answer = Some(&node.key);
                    current = node.right.as_ref();
                }
            }
        }
        return answer;
    } // end of method

    /// key未満の要素数を返す, 重複も数える
    #[inline(always)]
    pub fn count_less_than(&self, key: &T) -> usize {
        let mut answer = 0_usize;
        let mut current = self.root.as_ref();

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less | Ordering::Equal => current = node.left.as_ref(),
                Ordering::Greater => {
                    answer += Self::size_of(&node.left);
                    answer += node.node_count;
                    current = node.right.as_ref();
                }
            }
        }
        return answer;
    } // end of method

    /// key以下の要素数を返す, 重複も数える
    #[inline(always)]
    pub fn count_less_than_or_equal(&self, key: &T) -> usize {
        let mut answer = 0_usize;
        let mut current = self.root.as_ref();

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => current = node.left.as_ref(),
                Ordering::Equal | Ordering::Greater => {
                    answer += Self::size_of(&node.left);
                    answer += node.node_count;
                    current = node.right.as_ref();
                }
            }
        }

        return answer;
    } // end of method

    /// key未満のユニークキー数を返す
    #[inline(always)]
    pub fn count_unique_less_than(&self, key: &T) -> usize {
        let mut answer = 0_usize;
        let mut current = self.root.as_ref();

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less | Ordering::Equal => current = node.left.as_ref(),
                Ordering::Greater => {
                    answer += Self::unique_size_of(&node.left);
                    answer += 1;
                    current = node.right.as_ref();
                }
            }
        }
        return answer;
    } // end of method

    /// key以下のユニークキー数を返す
    #[inline(always)]
    pub fn count_unique_less_than_or_equal(&self, key: &T) -> usize {
        let mut answer = 0_usize;
        let mut current = self.root.as_ref();

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => current = node.left.as_ref(),
                Ordering::Equal | Ordering::Greater => {
                    answer += Self::unique_size_of(&node.left);
                    answer += 1;
                    current = node.right.as_ref();
                }
            }
        }
        return answer;
    } // end of method

    /// keyがユニークキー列の何番目かを返す
    #[inline(always)]
    pub fn unique_index_of(&self, key: &T) -> Option<usize> {
        let mut answer = 0_usize;
        let mut current = self.root.as_ref();

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => current = node.left.as_ref(),
                Ordering::Greater => {
                    answer += Self::unique_size_of(&node.left);
                    answer += 1;
                    current = node.right.as_ref();
                }
                Ordering::Equal => {
                    answer += Self::unique_size_of(&node.left);
                    return Some(answer);
                }
            }
        }
        return None;
    } // end of metho

    /// keyが重複込みの要素列で何番目かを返す
    #[inline(always)]
    pub fn index_of(&self, key: &T) -> Option<usize> {
        let mut answer = 0_usize;
        let mut current = self.root.as_ref();

        while let Some(node) = current {
            match (self.compare)(key, &node.key) {
                Ordering::Less => current = node.left.as_ref(),
                Ordering::Greater => {
                    answer += Self::size_of(&node.left);
                    answer += node.node_count;
                    current = node.right.as_ref();
                }
                Ordering::Equal => {
                    answer += Self::size_of(&node.left);
                    return Some(answer);
                }
            }
        }
        return None;
    } // end of method

    /// keyが重複込みの要素列で占める半開区間を返す
    #[inline(always)]
    pub fn index_range_of(&self, key: &T) -> Option<(usize, usize)> {
        let left = self.index_of(key)?;
        let right = left + self.count_of(key);
        return Some((left, right));
    } // end of method

    /// 昇順に並んだキーを返す
    /// 重複キーは重複個数分だけ返す
    #[inline(always)]
    pub fn keys(&self) -> Vec<&T> {
        let mut result = Vec::with_capacity(self.count());
        let mut stack: Vec<&Box<TreapSetNode<T>>> = Vec::new();
        let mut current = self.root.as_ref();

        while current.is_some() || !stack.is_empty() {
            while let Some(node) = current {
                stack.push(node);
                current = node.left.as_ref();
            }

            let node = stack.pop().unwrap();
            for _ in 0..node.node_count {
                result.push(&node.key);
            }
            current = node.right.as_ref();
        }
        return result;
    } // end of method

    /// 昇順に並んだユニークキーを返す
    #[inline(always)]
    pub fn unique_keys(&self) -> Vec<&T> {
        let mut result = Vec::with_capacity(self.unique_count);
        let mut stack: Vec<&Box<TreapSetNode<T>>> = Vec::new();
        let mut current = self.root.as_ref();

        while current.is_some() || !stack.is_empty() {
            while let Some(node) = current {
                stack.push(node);
                current = node.left.as_ref();
            }

            let node = stack.pop().unwrap();
            result.push(&node.key);
            current = node.right.as_ref();
        }
        return result;
    } // end of method

    /// [left_key, right_key] に含まれるキーを昇順で返す
    /// 重複キーは重複個数返す
    pub fn range_keys(&self, left_key: &T, right_key: &T) -> Vec<&T> {
        let mut result = Vec::new();
        let mut stack: Vec<&Box<TreapSetNode<T>>> = Vec::new();
        let mut current = self.root.as_ref();

        while current.is_some() || !stack.is_empty() {
            while let Some(node) = current {
                if (self.compare)(&node.key, left_key) == Ordering::Less {
                    current = node.right.as_ref();
                } else {
                    stack.push(node);
                    current = node.left.as_ref();
                }
            }

            let Some(node) = stack.pop() else {
                break;
            };
            if (self.compare)(&node.key, right_key) == Ordering::Greater {
                break;
            }

            for _ in 0..node.node_count {
                result.push(&node.key);
            }
            current = node.right.as_ref();
        }
        return result;
    } // end of method

    /// [left_key, right_key] に含まれるユニークキーを昇順で返す
    pub fn range_unique_keys(&self, left_key: &T, right_key: &T) -> Vec<&T> {
        let mut result = Vec::new();
        let mut stack: Vec<&Box<TreapSetNode<T>>> = Vec::new();
        let mut current = self.root.as_ref();

        while current.is_some() || !stack.is_empty() {
            while let Some(node) = current {
                if (self.compare)(&node.key, left_key) == Ordering::Less {
                    current = node.right.as_ref();
                } else {
                    stack.push(node);
                    current = node.left.as_ref();
                }
            }

            let Some(node) = stack.pop() else {
                break;
            };
            if (self.compare)(&node.key, right_key) == Ordering::Greater {
                break;
            }

            result.push(&node.key);
            current = node.right.as_ref();
        }

        return result;
    } // end of method

    // ======================================================================================
    //                                      内部関数
    // ======================================================================================

    /// 部分木の重複込みサイズ
    #[inline(always)]
    fn size_of(node: &Option<Box<TreapSetNode<T>>>) -> usize {
        // as_ref : &Option<T> を Option<&T> に
        // map_or : Someなら第二引数, Noneなら第一引数に
        return node.as_ref().map_or(0, |x| x.subtree_size);
    } // end of method

    /// 部分木のユニークサイズ
    #[inline(always)]
    fn unique_size_of(node: &Option<Box<TreapSetNode<T>>>) -> usize {
        return node.as_ref().map_or(0, |x| x.unique_size);
    } // end of method

    /// ノードの集約値を再計算
    #[inline(always)]
    fn update_node(node: &mut Box<TreapSetNode<T>>) {
        node.subtree_size = node.node_count + Self::size_of(&node.left) + Self::size_of(&node.right);
        node.unique_size = 1 + Self::unique_size_of(&node.left) + Self::unique_size_of(&node.right);
    } // end of method

    /// 右回転, 左の子のpriorityが高い場合に
    #[inline(always)]
    fn rotate_right(mut root: Box<TreapSetNode<T>>) -> Box<TreapSetNode<T>> {
        // take : 破壊的メソッド, 移動して元をNoneに
        let mut new_root = root.left.take().unwrap();
        root.left = new_root.right.take();
        Self::update_node(&mut root);
        new_root.right = Some(root);
        Self::update_node(&mut new_root);
        return new_root;
    } // end of method

    /// 左回転, 右の子のpriorityが高い場合に
    #[inline(always)]
    fn rotate_left(mut root: Box<TreapSetNode<T>>) -> Box<TreapSetNode<T>> {
        let mut new_root = root.right.take().unwrap();
        root.right = new_root.left.take();
        Self::update_node(&mut root);
        new_root.left = Some(root);
        Self::update_node(&mut new_root);
        return new_root;
    } // end of method

    /// keyを挿入する, 再帰なのでinlineにしないでもいいかな
    fn insert_node(
        root: Option<Box<TreapSetNode<T>>>,
        key: T,
        count: usize,
        priority: u64,
        compare: &F,
        inserted_new_key: &mut bool,
    ) -> Option<Box<TreapSetNode<T>>> {
        let Some(mut node) = root else {
            *inserted_new_key = true;
            return Some(Box::new(TreapSetNode::new(key, count, priority)));
        };

        match compare(&key, &node.key) {
            Ordering::Less => {
                node.left = Self::insert_node(node.left.take(), key, count, priority, compare, inserted_new_key);
                if let Some(left) = node.left.as_ref() {
                    if node.priority < left.priority {
                        node = Self::rotate_right(node);
                    }
                }
            }
            Ordering::Greater => {
                node.right = Self::insert_node(node.right.take(), key, count, priority, compare, inserted_new_key);
                if let Some(right) = node.right.as_ref() {
                    if node.priority < right.priority {
                        node = Self::rotate_left(node);
                    }
                }
            }
            Ordering::Equal => {
                node.node_count += count;
            }
        }

        Self::update_node(&mut node);
        return Some(node);
    } // end of method

    /// 全ての左keyが全ての右keyより小さい前提で, 2本のTreapを結合
    fn merge_nodes(
        left: Option<Box<TreapSetNode<T>>>,
        right: Option<Box<TreapSetNode<T>>>,
    ) -> Option<Box<TreapSetNode<T>>> {
        match (left, right) {
            (None, r) => return r,
            (l, None) => return l,
            (Some(mut l), Some(mut r)) => {
                if l.priority > r.priority {
                    l.right = Self::merge_nodes(l.right.take(), Some(r));
                    Self::update_node(&mut l);
                    return Some(l);
                } else {
                    r.left = Self::merge_nodes(Some(l), r.left.take());
                    Self::update_node(&mut r);
                    return Some(r);
                }
            }
        }
    } // end of method

    /// keyをcount個削除
    fn remove_node(
        root: Option<Box<TreapSetNode<T>>>,
        key: &T,
        count: usize,
        compare: &F,
        removed: &mut bool,
        removed_unique: &mut bool,
    ) -> Option<Box<TreapSetNode<T>>> {
        let mut node = root?;

        match compare(key, &node.key) {
            Ordering::Less => {
                node.left = Self::remove_node(node.left.take(), key, count, compare, removed, removed_unique);
                Self::update_node(&mut node);
                return Some(node);
            }
            Ordering::Greater => {
                node.right = Self::remove_node(node.right.take(), key, count, compare, removed, removed_unique);
                Self::update_node(&mut node);
                return Some(node);
            }
            Ordering::Equal => {
                *removed = true;
                if count < node.node_count {
                    node.node_count -= count;
                    Self::update_node(&mut node);
                    return Some(node);
                }

                *removed_unique = true;
                return Self::merge_nodes(node.left.take(), node.right.take());
            }
        }
    } // end of method

    /// keyを全て削除
    fn remove_all_node(
        root: Option<Box<TreapSetNode<T>>>,
        key: &T,
        compare: &F,
        removed: &mut bool,
        removed_unique: &mut bool,
    ) -> Option<Box<TreapSetNode<T>>> {
        let mut node = root?;

        match compare(key, &node.key) {
            Ordering::Less => {
                node.left = Self::remove_all_node(node.left.take(), key, compare, removed, removed_unique);
                Self::update_node(&mut node);
                return Some(node);
            }
            Ordering::Greater => {
                node.right = Self::remove_all_node(node.right.take(), key, compare, removed, removed_unique);
                Self::update_node(&mut node);
                return Some(node);
            }
            Ordering::Equal => {
                *removed = true;
                *removed_unique = true;
                return Self::merge_nodes(node.left.take(), node.right.take());
            }
        }
    } // end of method
} // end of impl TreapMultiSet<T, F>

impl<T> TreapMultiSet<T, fn(&T, &T) -> Ordering>
where
    T: Ord,
{
    /// Ordのcmpを使って空のTreapを作る
    #[inline(always)]
    pub fn new() -> Self {
        fn compare_ord<T>(left: &T, right: &T) -> Ordering
        where
            T: Ord,
        {
            return left.cmp(right);
        }
        return Self::with_compare(compare_ord::<T>);
    } // end of method
} // end of impl TreapMultiSet<T, fn(&T, &T)>

impl<T> Default for TreapMultiSet<T, fn(&T, &T) -> Ordering>
where
    T: Ord,
{
    /// Default では Ord の cmp を使います。
    #[inline(always)]
    fn default() -> Self {
        return Self::new();
    } // end of method
} // end of impl Default for TreapMultiSet<T, fn(&T, &T)>

// ======================================================================================
//
//                    2. 配列として使う Implicit Treap for i64
//
// ======================================================================================

/// 配列操作用のノードです
/// keyで並ぶのではなく, 左部分木のサイズによってindexが決まります
struct ImplicitTreapNode {
    /// この位置の値
    value: i64,

    /// Heap条件を保つためのpriority
    priority: u64,

    /// このノードを根とする部分木の要素数
    size: usize,

    /// 区間和
    sum: i64,

    /// 区間最大
    max_value: i64,

    /// 区間最小
    min_value: i64,

    /// 区間加算の遅延値
    lazy_add: i64,

    /// 区間反転の遅延フラグ
    reverse: bool,

    /// 左部分木
    left: Option<Box<ImplicitTreapNode>>,

    /// 右部分木
    right: Option<Box<ImplicitTreapNode>>,
} // end of struct ImplicitTreapNode

impl ImplicitTreapNode {
    /// 新しいノードを構築
    #[inline(always)]
    fn new(value: i64, priority: u64) -> Self {
        return Self {
            value,
            priority,
            size: 1,
            sum: value,
            max_value: value,
            min_value: value,
            lazy_add: 0,
            reverse: false,
            left: None,
            right: None,
        };
    } // end of method
} // end of impl ImplicitTreapNode

/// 配列として使えるTreap
///
///  - SplitとMerge : 期待 O(logN)
///  - index指定, insert, remove, get, set : 期待 O(logN)
///  - 区間反転 : 期待 O(logN)
///  - 区間加算 : 期待 O(logN)
///  - 区間最大, 区間最小, 区間和 : 期待 O(logN)
///  - 区間移動, 区間回転 : 期待 O(logN)
#[derive(Default)]
pub struct ImplicitTreap {
    /// Treapの根
    root: Option<Box<ImplicitTreapNode>>,

    /// priority生成用の乱数
    random: TreapRandom,
} // end of struct ImplicitTreap

impl Default for TreapRandom {
    /// default seedで乱数生成器を作成
    #[inline(always)]
    fn default() -> Self {
        return Self::new(0xCAFEBABEDEADBEEF);
    }
} // end of impl Default for TreapRandom

impl ImplicitTreap {
    // ======================================================================================
    //                                      構築
    // ======================================================================================

    /// 空の配列Treapを構築
    #[inline(always)]
    pub fn new() -> Self {
        return Self {
            root: None,
            random: TreapRandom::new(0xCAFEBABEDEADBEEF),
        };
    } // end of constructor

    /// seedを指定して空の配列Treapを構築
    #[inline(always)]
    pub fn with_seed(seed: u64) -> Self {
        return Self {
            root: None,
            random: TreapRandom::new(seed),
        };
    } // end of constructor

    // /// スライスからTreapを構築
    pub fn from_slice(values: &[i64]) -> Self {
        let mut treap = Self::new();
        for &value in values {
            treap.push_back(value);
        }
        return treap;
    } // end of method

    /// 要素数
    #[inline(always)]
    pub fn len(&self) -> usize {
        return Self::size_of(&self.root);
    } // end of method

    /// 空?
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.root.is_none();
    } // end of method

    /// 全要素を消します。
    #[inline(always)]
    pub fn clear(&mut self) {
        self.root = None;
    } // end of method

    // ======================================================================================
    //                                  split と merge
    // ======================================================================================

    /// 先頭left_len個と残りに分割
    /// selfは消費され, 左右2本のTreapを返す
    #[inline(always)]
    pub fn split(mut self, left_len: usize) -> (Self, Self) {
        let k = cmp::min(left_len, self.len());
        let (left_root, right_root) = Self::split_node(self.root.take(), k);

        let left = Self {
            root: left_root,
            random: TreapRandom::new(self.random.seed ^ 0x1111111111111111),
        };
        let right = Self {
            root: right_root,
            random: TreapRandom::new(self.random.seed ^ 0x2222222222222222),
        };
        return (left, right);
    } // end of method

    /// 2本のTreapを結合
    /// leftの全要素の後ろにrightの全要素を置く
    #[inline(always)]
    pub fn merge(mut left: Self, mut right: Self) -> Self {
        let root = Self::merge_node(left.root.take(), right.root.take());
        return Self {
            root,
            random: TreapRandom::new(left.random.seed ^ right.random.seed ^ 0x3333333333333333),
        };
    } // end of method

    /// otherを末尾に連結
    #[inline(always)]
    pub fn append(&mut self, mut other: Self) {
        self.root = Self::merge_node(self.root.take(), other.root.take());
    } // end of method

    // ======================================================================================
    //                                  index 操作
    // ======================================================================================

    /// 末尾に追加
    #[inline(always)]
    pub fn push_back(&mut self, value: i64) {
        let node = Some(Box::new(ImplicitTreapNode::new(value, self.random.next_u64())));
        self.root = Self::merge_node(self.root.take(), node);
    } // end of method

    /// priorityを指定して末尾に追加
    #[inline(always)]
    pub fn push_back_with_priority(&mut self, value: i64, priority: u64) {
        let node = Some(Box::new(ImplicitTreapNode::new(value, priority)));
        self.root = Self::merge_node(self.root.take(), node);
    } // end of method

    /// 先頭に追加
    #[inline(always)]
    pub fn push_front(&mut self, value: i64) {
        let node = Some(Box::new(ImplicitTreapNode::new(value, self.random.next_u64())));
        self.root = Self::merge_node(node, self.root.take());
    } // end of method

    /// priorityを指定して先頭に追加
    #[inline(always)]
    pub fn push_front_with_priority(&mut self, value: i64, priority: u64) {
        let node = Some(Box::new(ImplicitTreapNode::new(value, priority)));
        self.root = Self::merge_node(node, self.root.take());
    } // end of method

    /// indexの位置にvalueを挿入
    /// indexがlenより大きければ末尾に挿入
    #[inline(always)]
    pub fn insert(&mut self, index: usize, value: i64) {
        let k = cmp::min(index, self.len());
        let (left, right) = Self::split_node(self.root.take(), k);
        let node = Some(Box::new(ImplicitTreapNode::new(value, self.random.next_u64())));
        self.root = Self::merge_node(Self::merge_node(left, node), right);
    } // end of method

    /// priorityを指定してindexの位置にvalueを挿入
    /// indexがlenより大きければ末尾に挿入
    #[inline(always)]
    pub fn insert_with_priority(&mut self, index: usize, value: i64, priority: u64) {
        let k = cmp::min(index, self.len());
        let (left, right) = Self::split_node(self.root.take(), k);
        let node = Some(Box::new(ImplicitTreapNode::new(value, priority)));
        self.root = Self::merge_node(Self::merge_node(left, node), right);
    } // end of method

    /// indexの要素を削除して返す
    #[inline(always)]
    pub fn remove_at(&mut self, index: usize) -> Option<i64> {
        if self.len() <= index {
            return None;
        }

        let (left, rest) = Self::split_node(self.root.take(), index);
        let (middle, right) = Self::split_node(rest, 1);
        let answer = middle.map(|mut node| {
            Self::push_node(&mut node);
            node.value
        });
        self.root = Self::merge_node(left, right);
        return answer;
    } // end of method

    /// [left, right) を削除してVecとして返す
    #[inline(always)]
    pub fn remove_range(&mut self, left: usize, right: usize) -> Vec<i64> {
        let (l, r) = self.normalize_range(left, right);
        if l == r {
            return Vec::new();
        }

        let (a, bc) = Self::split_node(self.root.take(), l);
        let (b, c) = Self::split_node(bc, r - l);
        let mut removed = Self {
            root: b,
            random: self.random,
        };
        let answer = removed.to_vec();
        self.root = Self::merge_node(a, c);
        return answer;
    } // end of method

    /// indexの値を返す
    /// 遅延評価を押し下げるため, 可変参照で受け取り
    #[inline(always)]
    pub fn get(&mut self, index: usize) -> Option<i64> {
        if self.len() <= index {
            return None;
        }
        return Self::get_node(&mut self.root, index);
    } // end of method

    /// indexの値をvalueに変更
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: i64) -> bool {
        if self.len() <= index {
            return false;
        }

        let (left, rest) = Self::split_node(self.root.take(), index);
        let (mut middle, right) = Self::split_node(rest, 1);
        if let Some(node) = middle.as_mut() {
            Self::push_node(node);
            node.value = value;
            node.sum = value;
            node.max_value = value;
            node.min_value = value;
            node.lazy_add = 0;
            Self::update_node(node);
        }
        self.root = Self::merge_node(Self::merge_node(left, middle), right);
        return true;
    } // end of method

    // ======================================================================================
    //                                  区間更新と区間取得
    // ======================================================================================

    /// [left, right) にdeltaを加算
    #[inline(always)]
    pub fn range_add(&mut self, left: usize, right: usize, delta: i64) {
        let (l, r) = self.normalize_range(left, right);
        if l == r {
            return;
        }

        let (a, bc) = Self::split_node(self.root.take(), l);
        let (mut b, c) = Self::split_node(bc, r - l);
        if let Some(node) = b.as_mut() {
            Self::apply_add(node, delta);
        }
        self.root = Self::merge_node(Self::merge_node(a, b), c);
    } // end of method

    /// [left, right) を反転
    #[inline(always)]
    pub fn range_reverse(&mut self, left: usize, right: usize) {
        let (l, r) = self.normalize_range(left, right);
        if l == r {
            return;
        }

        let (a, bc) = Self::split_node(self.root.take(), l);
        let (mut b, c) = Self::split_node(bc, r - l);
        if let Some(node) = b.as_mut() {
            Self::apply_reverse(node);
        }
        self.root = Self::merge_node(Self::merge_node(a, b), c);
    } // end of method

    /// [left, right) の最大値
    #[inline(always)]
    pub fn range_max(&mut self, left: usize, right: usize) -> Option<i64> {
        let (l, r) = self.normalize_range(left, right);
        if l == r {
            return None;
        }

        let (a, bc) = Self::split_node(self.root.take(), l);
        let (b, c) = Self::split_node(bc, r - l);
        let answer = b.as_ref().map(|node| node.max_value);
        self.root = Self::merge_node(Self::merge_node(a, b), c);
        return answer;
    } // end of method

    /// [left, right) の最小値
    #[inline(always)]
    pub fn range_min(&mut self, left: usize, right: usize) -> Option<i64> {
        let (l, r) = self.normalize_range(left, right);
        if l == r {
            return None;
        }

        let (a, bc) = Self::split_node(self.root.take(), l);
        let (b, c) = Self::split_node(bc, r - l);
        let answer = b.as_ref().map(|node| node.min_value);
        self.root = Self::merge_node(Self::merge_node(a, b), c);
        return answer;
    } // end of method

    /// [left, right) の和
    #[inline(always)]
    pub fn range_sum(&mut self, left: usize, right: usize) -> i64 {
        let (l, r) = self.normalize_range(left, right);
        if l == r {
            return 0;
        }

        let (a, bc) = Self::split_node(self.root.take(), l);
        let (b, c) = Self::split_node(bc, r - l);
        let answer = b.as_ref().map_or(0, |node| node.sum);
        self.root = Self::merge_node(Self::merge_node(a, b), c);
        return answer;
    } // end of method

    /// 配列全体の最大値
    #[inline(always)]
    pub fn all_max(&self) -> Option<i64> {
        return self.root.as_ref().map(|node| node.max_value);
    } // end of method

    /// 配列全体の最小値
    #[inline(always)]
    pub fn all_min(&self) -> Option<i64> {
        return self.root.as_ref().map(|node| node.min_value);
    } // end of method

    /// 配列全体の和
    #[inline(always)]
    pub fn all_sum(&self) -> i64 {
        return self.root.as_ref().map_or(0, |node| node.sum);
    } // end of method

    // ======================================================================================
    //                                  便利な配列操作関連
    // ======================================================================================

    /// [left, right) を右にk個回転
    ///  → [1, 2, 3, 4, 5] の [1, 5) を右に 1 回転すると [1, 5, 2, 3, 4]
    #[inline(always)]
    pub fn rotate_right_range(&mut self, left: usize, right: usize, k: usize) {
        let (l, r) = self.normalize_range(left, right);
        let len = r - l;
        if len == 0 {
            return;
        }

        let shift = k % len;
        if shift == 0 {
            return;
        }

        let (a, bcd) = Self::split_node(self.root.take(), l);
        let (bc, d) = Self::split_node(bcd, len);
        let (b, c) = Self::split_node(bc, len - shift);
        let rotated = Self::merge_node(c, b);
        self.root = Self::merge_node(Self::merge_node(a, rotated), d);
    } // end of method

    /// [left, right) を左に k 個回転
    #[inline(always)]
    pub fn rotate_left_range(&mut self, left: usize, right: usize, k: usize) {
        let (l, r) = self.normalize_range(left, right);
        let len = r - l;
        if len == 0 {
            return;
        }

        let shift = k % len;
        if shift == 0 {
            return;
        }

        self.rotate_right_range(l, r, len - shift);
    } // end of method

    /// [left, right) を切り出してtoの位置に挿入
    /// toは切り出した後の配列における挿入位置として扱う
    pub fn move_range(&mut self, left: usize, right: usize, to: usize) {
        let (l, r) = self.normalize_range(left, right);
        if l == r {
            return;
        }

        let len = r - l;
        let (a, bc) = Self::split_node(self.root.take(), l);
        let (b, c) = Self::split_node(bc, len);
        let without = Self::merge_node(a, c);
        let without_len = Self::size_of(&without);
        let insert_pos = cmp::min(to, without_len);
        let (left_part, right_part) = Self::split_node(without, insert_pos);
        self.root = Self::merge_node(Self::merge_node(left_part, b), right_part);
    } // end of method

    /// 現在の配列を Vec にして返す
    /// 遅延評価を押し下げるため, 可変参照で受けとり
    #[inline(always)]
    pub fn to_vec(&mut self) -> Vec<i64> {
        let mut result = Vec::with_capacity(self.len());
        Self::collect_values(&mut self.root, &mut result);
        return result;
    } // end of method

    // ======================================================================================
    //                                      内部関数
    // ======================================================================================

    /// 指定範囲を [0, len]に丸める
    #[inline(always)]
    fn normalize_range(&self, left: usize, right: usize) -> (usize, usize) {
        let len = self.len();
        let l = cmp::min(left, len);
        let r = cmp::min(right, len);
        if r < l {
            return (l, l);
        }
        return (l, r);
    } // end of method

    /// 部分木サイズ
    #[inline(always)]
    fn size_of(node: &Option<Box<ImplicitTreapNode>>) -> usize {
        return node.as_ref().map_or(0, |x| x.size);
    } // end of method

    /// 部分木和
    #[inline(always)]
    fn sum_of(node: &Option<Box<ImplicitTreapNode>>) -> i64 {
        return node.as_ref().map_or(0, |x| x.sum);
    } // end of method

    /// 部分木最大値
    #[inline(always)]
    fn max_of(node: &Option<Box<ImplicitTreapNode>>) -> i64 {
        return node.as_ref().map_or(i64::MIN, |x| x.max_value);
    } // end of method

    /// 部分木最小値
    #[inline(always)]
    fn min_of(node: &Option<Box<ImplicitTreapNode>>) -> i64 {
        return node.as_ref().map_or(i64::MAX, |x| x.min_value);
    } // end of method

    /// ノードの集約値を再計算
    #[inline(always)]
    fn update_node(node: &mut Box<ImplicitTreapNode>) {
        node.size = 1 + Self::size_of(&node.left) + Self::size_of(&node.right);
        node.sum = node.value + Self::sum_of(&node.left) + Self::sum_of(&node.right);
        node.max_value = cmp::max(node.value, cmp::max(Self::max_of(&node.left), Self::max_of(&node.right)));
        node.min_value = cmp::min(node.value, cmp::min(Self::min_of(&node.left), Self::min_of(&node.right)));
    } // end of emtehod

    /// ノード全体に加算を適用
    /// 子へはまだ降ろさず, lazy_addに貯める
    #[inline(always)]
    fn apply_add(node: &mut Box<ImplicitTreapNode>, delta: i64) {
        node.value += delta;
        node.sum += delta * node.size as i64;
        node.max_value += delta;
        node.min_value += delta;
        node.lazy_add += delta;
    } // end of method

    /// ノード全体に反転を適用
    /// 左右の子を入れ替え, reverseフラグを反転
    #[inline(always)]
    fn apply_reverse(node: &mut Box<ImplicitTreapNode>) {
        swap(&mut node.left, &mut node.right);
        node.reverse = !node.reverse;
    } // end of method

    /// 遅延評価を子へ押し下げる
    #[inline(always)]
    fn push_node(node: &mut Box<ImplicitTreapNode>) {
        if node.reverse {
            if let Some(left) = node.left.as_mut() {
                Self::apply_reverse(left);
            }
            if let Some(right) = node.right.as_mut() {
                Self::apply_reverse(right);
            }
            node.reverse = false;
        }

        if node.lazy_add != 0 {
            let delta = node.lazy_add;
            if let Some(left) = node.left.as_mut() {
                Self::apply_add(left, delta);
            }
            if let Some(right) = node.right.as_mut() {
                Self::apply_add(right, delta);
            }
            node.lazy_add = 0;
        }
    } // end of method

    /// leftの後ろにrightを結合
    fn merge_node(
        left: Option<Box<ImplicitTreapNode>>,
        right: Option<Box<ImplicitTreapNode>>,
    ) -> Option<Box<ImplicitTreapNode>> {
        match (left, right) {
            (None, r) => return r,
            (l, None) => return l,
            (Some(mut l), Some(mut r)) => {
                if l.priority > r.priority {
                    Self::push_node(&mut l);
                    l.right = Self::merge_node(l.right.take(), Some(r));
                    Self::update_node(&mut l);
                    return Some(l);
                } else {
                    Self::push_node(&mut r);
                    r.left = Self::merge_node(Some(l), r.left.take());
                    Self::update_node(&mut r);
                    return Some(r);
                }
            }
        }
    } // end of method

    /// 先頭k個と残りに分割
    fn split_node(
        root: Option<Box<ImplicitTreapNode>>,
        k: usize,
    ) -> (Option<Box<ImplicitTreapNode>>, Option<Box<ImplicitTreapNode>>) {
        let Some(mut node) = root else {
            return (None, None);
        };

        Self::push_node(&mut node);
        let left_size = Self::size_of(&node.left);

        if k <= left_size {
            let (a, b) = Self::split_node(node.left.take(), k);
            node.left = b;
            Self::update_node(&mut node);
            return (a, Some(node));
        } else {
            let (a, b) = Self::split_node(node.right.take(), k - left_size - 1);
            node.right = a;
            Self::update_node(&mut node);
            return (Some(node), b);
        }
    } // end of method

    /// indexの値を取得
    fn get_node(root: &mut Option<Box<ImplicitTreapNode>>, mut index: usize) -> Option<i64> {
        let node = root.as_mut()?;

        Self::push_node(node);
        let left_size = Self::size_of(&node.left);

        if index < left_size {
            return Self::get_node(&mut node.left, index);
        }

        index -= left_size;
        if index == 0 {
            return Some(node.value);
        }
        return Self::get_node(&mut node.right, index - 1);
    } // end of method

    /// 中間順で値を取り出し
    fn collect_values(root: &mut Option<Box<ImplicitTreapNode>>, result: &mut Vec<i64>) {
        let Some(node) = root.as_mut() else {
            return;
        };

        Self::push_node(node);
        Self::collect_values(&mut node.left, result);
        result.push(node.value);
        Self::collect_values(&mut node.right, result);
        Self::update_node(node);
    } // end of method
} // end of impl ImplicitTreap
