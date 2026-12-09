// 赤黒木 SortedMap（高速版）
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
//                                   赤黒木 SortedMap（高速版）
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/9a4fd5b0ec3e19b5/src/red_black_sorted_map_fast.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/621a88eeea77c8d8aaccdb3bafe1e99b3dec5d1c/src/red_black_sorted_map_fast.rs

/// 添字0は黒・部分木サイズ0の番兵。公開するスロット数には含まない。
const RB_MAP_FAST_NIL: usize = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RBMapFastColor {
    Black = 0,
    Red = 1,
}

struct RBMapFastNode<K, V> {
    entry: Option<(K, V)>,
    subtree_size: usize,
    left: usize,
    right: usize,
    // 下位1ビットが色、残りが親の添字。空きノードでは次の空き添字を格納する。
    // 非ゼロサイズのノードを保持する Vec の添字は isize::MAX 未満なので1ビットシフトできる。
    parent_and_color: usize,
}

impl<K, V> RBMapFastNode<K, V> {
    fn sentinel() -> Self {
        Self {
            entry: None,
            subtree_size: 0,
            left: 0,
            right: 0,
            parent_and_color: 0,
        }
    }

    #[inline(always)]
    fn new(key: K, value: V, color: RBMapFastColor, parent: usize) -> Self {
        Self {
            entry: Some((key, value)),
            subtree_size: 1,
            left: 0,
            right: 0,
            parent_and_color: (parent << 1) | color as usize,
        }
    }

    #[inline(always)]
    fn entry(&self) -> &(K, V) {
        self.entry.as_ref().expect("使用中のノードにキーがありません")
    }

    #[inline(always)]
    fn key(&self) -> &K {
        &self.entry().0
    }

    #[inline(always)]
    fn value(&self) -> &V {
        &self.entry().1
    }

    #[inline(always)]
    fn value_mut(&mut self) -> &mut V {
        &mut self.entry.as_mut().expect("使用中のノードに値がありません").1
    }

    #[inline(always)]
    fn parent(&self) -> usize {
        self.parent_and_color >> 1
    }

    #[inline(always)]
    fn set_parent(&mut self, parent: usize) {
        self.parent_and_color = (parent << 1) | (self.parent_and_color & 1);
    }

    #[inline(always)]
    fn color(&self) -> RBMapFastColor {
        if self.parent_and_color & 1 == 0 { RBMapFastColor::Black } else { RBMapFastColor::Red }
    }

    #[inline(always)]
    fn set_color(&mut self, color: RBMapFastColor) {
        self.parent_and_color = (self.parent_and_color & !1) | color as usize;
    }
}

/// 標準の Ord 比較を使う赤黒木 SortedDictionary。
/// これを使うと比較関数を明示せずに `OrdRBTreeSortedDictionaryFast::<K, V>::new()` で作れる。
pub type OrdRBTreeSortedDictionaryFast<K, V> = RBTreeSortedDictionaryFast<K, V, fn(&K, &K) -> Ordering>;

/// 名前を短くしたい場合の別名
pub type OrdRBTreeMapFast<K, V> = OrdRBTreeSortedDictionaryFast<K, V>;

/// 順序付き連想配列
///
/// C# の SortedDictionary<TKey, TValue> のように,
/// キーで常にソートされた状態を保つ Dictionary。
///
/// - 追加/上書き/削除/検索 : O(logN)
/// - LowerBound / UpperBound : O(logN)
/// - 0-indexedでK番目取得 : O(logN)
/// - 同じキーは重複させず, 値の上書き対象として扱う
/// - 比較関数がEqualで返したものを等価なキーとして扱う
pub struct RBTreeSortedDictionaryFast<K, V, F>
where
    F: Fn(&K, &K) -> Ordering,
{
    /// 木の根
    root: usize,

    /// 最小ノード, 空木ならRB_MAP_FAST_NIL
    first: usize,

    /// 最大ノード, 空木ならRB_MAP_FAST_NIL
    last: usize,

    /// キーの個数
    count: usize,

    /// 使用中スロットと空きスロットをまとめて持つ配列
    /// Vec::removeは使用しない
    /// 添字を安定させるため、削除時はfreeスロットに置き換え
    nodes: Vec<RBMapFastNode<K, V>>,

    /// 空きスロットの先頭, 空きがなければRB_MAP_FAST_NIL
    free_head: usize,

    /// 空きスロット数
    /// 統計用, 探索や更新の本体には使用しない
    free_count: usize,

    /// 比較関数
    /// compare(a, b) == Ordering::Less → a は bより左側
    /// compare(a, b) == Ordering::Equal → SortedDictionary上は同じキーとして扱う
    compare: F,
} // end of struct

impl<K, V, F> RBTreeSortedDictionaryFast<K, V, F>
where
    F: Fn(&K, &K) -> Ordering,
{
    // ======================================================================================
    //
    //                                        構築・基本参照
    //
    // ======================================================================================

    /// 比較関数を指定して空の木を作る
    #[inline(always)]
    pub fn with_compare(compare: F) -> Self {
        Self::with_capacity_and_compare(0, compare)
    }

    /// 比較関数を指定して、容量を予約した空の木を作る
    #[inline(always)]
    pub fn with_capacity_and_compare(capacity: usize, compare: F) -> Self {
        let mut nodes = Vec::with_capacity(capacity.checked_add(1).expect("容量が大きすぎます"));
        nodes.push(RBMapFastNode::sentinel());
        return Self {
            root: RB_MAP_FAST_NIL,
            first: RB_MAP_FAST_NIL,
            last: RB_MAP_FAST_NIL,
            count: 0,
            nodes,
            free_head: RB_MAP_FAST_NIL,
            free_count: 0,
            compare,
        };
    } // end of method

    /// キーの個数を返す
    #[inline(always)]
    pub fn count(&self) -> usize {
        return self.count;
    } // end of method

    /// rootの subtree_size からキーの個数を返す
    /// 基本的には count() と同じ値になる
    #[inline(always)]
    pub fn count_by_tree(&self) -> usize {
        return self.subtree_size_of(self.root);
    } // end of method

    /// 木が空かどうかを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.root == RB_MAP_FAST_NIL;
    } // end of method

    /// 内部Vecのスロット数を返す
    ///  → 使用中スロットと空きスロットの合計
    #[inline(always)]
    pub fn slot_count(&self) -> usize {
        return self.nodes.len() - 1;
    } // end of method

    /// 使用中スロット数を返す
    #[inline(always)]
    pub fn used_slot_count(&self) -> usize {
        return self.slot_count() - self.free_count;
    } // end of method

    /// 空きスロット数を返す
    #[inline(always)]
    pub fn free_slot_count(&self) -> usize {
        return self.free_count;
    } // end of method

    /// 最小キーを返す
    #[inline(always)]
    pub fn first_key(&self) -> Option<&K> {
        if self.first == RB_MAP_FAST_NIL {
            return None;
        }
        return Some(self.node(self.first).key());
    } // end of method

    /// 最大キーを返す
    #[inline(always)]
    pub fn last_key(&self) -> Option<&K> {
        if self.last == RB_MAP_FAST_NIL {
            return None;
        }
        return Some(self.node(self.last).key());
    } // end of method

    /// 最小キーと値を返す
    #[inline(always)]
    pub fn first_key_value(&self) -> Option<(&K, &V)> {
        if self.first == RB_MAP_FAST_NIL {
            return None;
        }
        let node: &RBMapFastNode<K, V> = self.node(self.first);
        return Some((node.key(), node.value()));
    } // end of method

    /// 最大キーと値を返す
    #[inline(always)]
    pub fn last_key_value(&self) -> Option<(&K, &V)> {
        if self.last == RB_MAP_FAST_NIL {
            return None;
        }
        let node: &RBMapFastNode<K, V> = self.node(self.last);
        return Some((node.key(), node.value()));
    } // end of method

    /// キーが存在するかを返す
    #[inline(always)]
    pub fn contains_key(&self, key: &K) -> bool {
        return self.find_node_index(key) != RB_MAP_FAST_NIL;
    } // end of method

    /// キーに対応する値を返す
    #[inline(always)]
    pub fn get(&self, key: &K) -> Option<&V> {
        let index: usize = self.find_node_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }
        return Some(self.node(index).value());
    } // end of method

    /// キーに対応する値を可変参照で返す
    /// 値だけを書き換えたい場合に使う
    #[inline(always)]
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let index: usize = self.find_node_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }
        return Some(self.node_mut(index).value_mut());
    } // end of method

    /// キーが存在するなら, 木の中に保存されているキーと値への参照を返す
    /// 比較関数では等価でも, キー値として完全一致しない型を使う場合に便利
    #[inline(always)]
    pub fn get_key_value(&self, key: &K) -> Option<(&K, &V)> {
        let index: usize = self.find_node_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }
        let node: &RBMapFastNode<K, V> = self.node(index);
        return Some((node.key(), node.value()));
    } // end of method

    /// キーと値を追加する
    ///
    /// すでに同じキーが存在する場合は追加せず false を返す。
    /// C# の SortedDictionary.Add に近い動き。
    /// 競プロ用に panic ではなく bool で返す。
    #[inline(always)]
    pub fn add(&mut self, key: K, value: V) -> bool {
        return self.add_new(key, value);
    } // end of method

    /// キーと値を追加または上書きする
    ///
    /// - 新規キーなら None
    /// - 既存キーなら古い値を Some(old_value) で返す
    ///
    /// Rust標準の BTreeMap::insert に近い動き。
    #[inline(always)]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        return self.insert_or_replace(key, value);
    } // end of method

    /// 既存キーの値だけを上書きする
    /// キーが存在すれば true, 存在しなければ false
    #[inline(always)]
    pub fn set(&mut self, key: &K, value: V) -> bool {
        let index: usize = self.find_node_index(key);
        if index == RB_MAP_FAST_NIL {
            return false;
        }
        drop(replace(self.node_mut(index).value_mut(), value));
        return true;
    } // end of method

    /// キーを削除する
    /// 1個以上削除できたらtrue, 存在しなければfalse
    ///
    /// 値を返す形にすると V: Clone などを要求しやすいので,
    /// ここでは元の MultiSet と同じく bool を返す設計にしている
    #[inline(always)]
    pub fn remove(&mut self, key: &K) -> bool {
        let z: usize = self.find_node_index(key);
        if z == RB_MAP_FAST_NIL {
            return false;
        }

        self.remove_node(z);
        return true;
    } // end of method

    /// 0-indexedでindex番目のキーと値を返す
    #[inline(always)]
    pub fn get_at(&self, mut index: usize) -> Option<(&K, &V)> {
        if self.count <= index {
            return None;
        }

        let mut current: usize = self.root;
        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            let left_size: usize = self.subtree_size_of(node.left);

            if index < left_size {
                current = node.left;
                continue;
            }

            index -= left_size;

            if index == 0 {
                return Some((node.key(), node.value()));
            }

            index -= 1;
            current = node.right;
        }

        return None;
    } // end of method

    /// キーが存在すればその値への可変参照を返す
    /// 存在しなければdefault_valueを追加して, その値への可変参照を返す
    /// 標準ライブラリのentry(key).or_insert(value)の役割
    #[inline(always)]
    pub fn get_or_insert(&mut self, key: K, default_value: V) -> &mut V {
        return self.get_or_insert_with(key, || default_value);
    } // end of method

    /// キーが存在すればその値への可変参照を返す
    /// 存在しなければdefault_valueを追加して, その値への可変参照を返す
    /// 標準ライブラリのentry(key).or_insert_with(function)に近い動き
    /// Vec::new のように、必要なときだけ初期値を作りたい場合はこちらを使う
    #[inline(always)]
    pub fn get_or_insert_with<G>(&mut self, key: K, default_value_factory: G) -> &mut V
    where
        G: FnOnce() -> V,
    {
        let index = match self.insertion_site(&key) {
            Ok(index) => index,
            Err((parent, left)) => self.insert_at(key, default_value_factory(), parent, left),
        };
        self.node_mut(index).value_mut()
    }

    /// 0-indexedでindex番目のキーを返す
    #[inline(always)]
    pub fn key_at(&self, index: usize) -> Option<&K> {
        let (key, _value) = self.get_at(index)?;
        return Some(key);
    } // end of method

    /// 0-indexedでindex番目の値を返す
    #[inline(always)]
    pub fn value_at(&self, index: usize) -> Option<&V> {
        let (_key, value) = self.get_at(index)?;
        return Some(value);
    } // end of method

    /// key以上の最小キーを返す
    #[inline(always)]
    pub fn lower_bound_key(&self, key: &K) -> Option<&K> {
        let index: usize = self.lower_bound_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// key以上の最小キーと値を返す
    #[inline(always)]
    pub fn lower_bound_key_value(&self, key: &K) -> Option<(&K, &V)> {
        let index: usize = self.lower_bound_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }
        let node: &RBMapFastNode<K, V> = self.node(index);
        return Some((node.key(), node.value()));
    } // end of method

    /// keyより大きい最小のキーを返す
    #[inline(always)]
    pub fn upper_bound_key(&self, key: &K) -> Option<&K> {
        let index: usize = self.upper_bound_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// keyより大きい最小のキーと値を返す
    #[inline(always)]
    pub fn upper_bound_key_value(&self, key: &K) -> Option<(&K, &V)> {
        let index: usize = self.upper_bound_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }
        let node: &RBMapFastNode<K, V> = self.node(index);
        return Some((node.key(), node.value()));
    } // end of method

    /// key未満の最大のキーを返す
    #[inline(always)]
    pub fn less_than_max_key(&self, key: &K) -> Option<&K> {
        let index: usize = self.less_than_max_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// key未満の最大のキーと値を返す
    #[inline(always)]
    pub fn less_than_max_key_value(&self, key: &K) -> Option<(&K, &V)> {
        let index: usize = self.less_than_max_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }
        let node: &RBMapFastNode<K, V> = self.node(index);
        return Some((node.key(), node.value()));
    } // end of method

    /// key以下の最大キーを返す
    #[inline(always)]
    pub fn less_than_or_equal_max_key(&self, key: &K) -> Option<&K> {
        let index: usize = self.less_than_or_equal_max_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// key以下の最大キーと値を返す
    #[inline(always)]
    pub fn less_than_or_equal_max_key_value(&self, key: &K) -> Option<(&K, &V)> {
        let index: usize = self.less_than_or_equal_max_index(key);
        if index == RB_MAP_FAST_NIL {
            return None;
        }
        let node: &RBMapFastNode<K, V> = self.node(index);
        return Some((node.key(), node.value()));
    } // end of method

    /// key未満のキー数を返す
    #[inline(always)]
    pub fn count_less_than(&self, key: &K) -> usize {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less | Ordering::Equal => {
                    current = node.left;
                }
                Ordering::Greater => {
                    answer += self.subtree_size_of(node.left);
                    answer += 1;
                    current = node.right;
                }
            }
        }
        return answer;
    } // end of method

    /// key以下のキー数を返す
    #[inline(always)]
    pub fn count_less_than_or_equal(&self, key: &K) -> usize {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Equal | Ordering::Greater => {
                    answer += self.subtree_size_of(node.left);
                    answer += 1;
                    current = node.right;
                }
            }
        }

        return answer;
    } // end of method

    /// keyがキー列の何番目かを返す
    /// 0-indexed
    /// keyが存在しなければNone
    #[inline(always)]
    pub fn index_of(&self, key: &K) -> Option<usize> {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Greater => {
                    answer += self.subtree_size_of(node.left);
                    answer += 1;
                    current = node.right;
                }
                Ordering::Equal => {
                    answer += self.subtree_size_of(node.left);
                    return Some(answer);
                }
            }
        }
        return None;
    } // end of method

    /// 昇順に並んだキーを返す
    /// 大量データで毎回呼ぶとVecを作るので必要な場面だけで
    #[inline(always)]
    pub fn keys(&self) -> Vec<&K> {
        let mut result: Vec<&K> = Vec::with_capacity(self.count);
        let mut current: usize = self.first;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            result.push(node.key());
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// 昇順に並んだ値を返す
    /// キー順に対応した値の列になる
    #[inline(always)]
    pub fn values(&self) -> Vec<&V> {
        let mut result: Vec<&V> = Vec::with_capacity(self.count);
        let mut current: usize = self.first;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            result.push(node.value());
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// 昇順に並んだキーと値を返す
    #[inline(always)]
    pub fn items(&self) -> Vec<(&K, &V)> {
        let mut result: Vec<(&K, &V)> = Vec::with_capacity(self.count);
        let mut current: usize = self.first;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            result.push((node.key(), node.value()));
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// 木を空にする
    /// 全てのkey/valueをdrop, 空きスロットも消す
    #[inline(always)]
    pub fn clear(&mut self) {
        self.root = RB_MAP_FAST_NIL;
        self.first = RB_MAP_FAST_NIL;
        self.last = RB_MAP_FAST_NIL;
        self.count = 0;
        self.free_head = RB_MAP_FAST_NIL;
        self.free_count = 0;
        self.nodes.truncate(1);
    } // end of method

    /// Vecのcapacityを返す
    #[inline(always)]
    pub fn capacity(&self) -> usize {
        return self.nodes.capacity() - 1;
    } // end of method

    /// 追加される可能性があるキー数だけ容量を予約
    #[inline(always)]
    pub fn reserve_slots(&mut self, additional: usize) {
        self.nodes.reserve(additional);
    } // end of method

    /// [left_key, right_key] に含まれるキーを昇順で返す
    #[inline(always)]
    pub fn range_keys(&self, left_key: &K, right_key: &K) -> Vec<&K> {
        let mut result: Vec<&K> = Vec::new();

        // left_key以上の最初のノードから
        let mut current: usize = self.lower_bound_index(left_key);

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);

            // node.keyがright_keyを超えたら区間外
            if (self.compare)(node.key(), right_key) == Ordering::Greater {
                break;
            }

            result.push(node.key());

            // 中間順で次のノードへ
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// [left_key, right_key] に含まれる値をキー昇順で返す
    #[inline(always)]
    pub fn range_values(&self, left_key: &K, right_key: &K) -> Vec<&V> {
        let mut result: Vec<&V> = Vec::new();

        // left_key以上の最初のノードから
        let mut current: usize = self.lower_bound_index(left_key);

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);

            // node.keyがright_keyを超えたら区間外
            if (self.compare)(node.key(), right_key) == Ordering::Greater {
                break;
            }

            result.push(node.value());

            // 中間順で次のノードへ
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// [left_key, right_key] に含まれるキーと値を昇順で返す
    #[inline(always)]
    pub fn range_items(&self, left_key: &K, right_key: &K) -> Vec<(&K, &V)> {
        let mut result: Vec<(&K, &V)> = Vec::new();

        // left_key以上の最初のノードから
        let mut current: usize = self.lower_bound_index(left_key);

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);

            // node.keyがright_keyを超えたら区間外
            if (self.compare)(node.key(), right_key) == Ordering::Greater {
                break;
            }

            result.push((node.key(), node.value()));

            // 中間順で次のノードへ
            current = self.next_index(current);
        }
        return result;
    } // end of method

    // ======================================================================================
    //
    //                                    赤黒木内部メソッド
    //
    // ======================================================================================

    #[inline(always)]
    fn node(&self, index: usize) -> &RBMapFastNode<K, V> {
        &self.nodes[index]
    }

    #[inline(always)]
    fn node_mut(&mut self, index: usize) -> &mut RBMapFastNode<K, V> {
        debug_assert_ne!(index, RB_MAP_FAST_NIL);
        &mut self.nodes[index]
    }

    #[inline(always)]
    fn allocate_node(&mut self, key: K, value: V, color: RBMapFastColor, parent: usize) -> usize {
        let node = RBMapFastNode::new(key, value, color, parent);
        let index = self.free_head;
        if index != RB_MAP_FAST_NIL {
            debug_assert!(self.nodes[index].entry.is_none());
            self.free_head = self.nodes[index].parent();
            self.free_count -= 1;
            self.nodes[index] = node;
            return index;
        }
        let index = self.nodes.len();
        self.nodes.push(node);
        index
    }

    /// キーと値の Drop より先に、木から外したスロットをフリーリストへ戻す。
    #[inline(always)]
    fn free_node(&mut self, index: usize) {
        let next = self.free_head;
        let node = self.node_mut(index);
        let entry = node.entry.take();
        debug_assert!(entry.is_some());
        node.parent_and_color = next << 1;
        self.free_head = index;
        self.free_count += 1;
        drop(entry);
    }

    /// ノードの色を返す
    /// RB_MAP_FAST_NILは葉なので黒
    #[inline(always)]
    fn color_of(&self, index: usize) -> RBMapFastColor {
        return self.node(index).color();
    } // end of method

    /// ノードが赤？
    #[inline(always)]
    fn is_red(&self, index: usize) -> bool {
        return self.color_of(index) == RBMapFastColor::Red;
    } // end of method

    /// ノードが黒？
    #[inline(always)]
    fn is_black(&self, index: usize) -> bool {
        return self.color_of(index) == RBMapFastColor::Black;
    } // end of method

    /// 指定ノードが左の子？
    #[inline(always)]
    fn is_left_child(&self, child: usize, parent: usize) -> bool {
        return self.node(parent).left == child;
    } // end of method

    /// 指定ノードが右の子？
    #[inline(always)]
    fn is_right_child(&self, child: usize, parent: usize) -> bool {
        return self.node(parent).right == child;
    } // end of method

    /// 部分木サイズを返す
    /// RB_MAP_FAST_NILは空部分木なので0
    #[inline(always)]
    fn subtree_size_of(&self, index: usize) -> usize {
        return self.node(index).subtree_size;
    } // end of method

    /// ノードの部分木サイズを再計算
    ///  - subtree_size : このノードを根とする部分木のキー数
    #[inline(always)]
    fn update_size(&mut self, index: usize) {
        if index == RB_MAP_FAST_NIL {
            return;
        }

        let left: usize = self.node(index).left;
        let right: usize = self.node(index).right;

        let left_size: usize = self.subtree_size_of(left);
        let right_size: usize = self.subtree_size_of(right);

        let node: &mut RBMapFastNode<K, V> = self.node_mut(index);
        node.subtree_size = 1 + left_size + right_size;
    } // end of method

    /// 指定ノードから根まで部分木サイズを再計算
    #[inline(always)]
    fn update_size_to_root(&mut self, mut index: usize) {
        while index != RB_MAP_FAST_NIL {
            self.update_size(index);
            index = self.node(index).parent();
        }
    } // end of method

    /// 左回転
    /// x の右の子 y を上に持ち上げる
    #[inline(always)]
    fn rotate_left(&mut self, x: usize) {
        let total = self.node(x).subtree_size;
        let y: usize = self.node(x).right;
        if y == RB_MAP_FAST_NIL {
            return;
        }

        let y_left: usize = self.node(y).left;
        self.node_mut(x).right = y_left;
        if y_left != RB_MAP_FAST_NIL {
            self.node_mut(y_left).set_parent(x);
        }

        let x_parent: usize = self.node(x).parent();
        self.node_mut(y).set_parent(x_parent);

        if x_parent == RB_MAP_FAST_NIL {
            self.root = y;
        } else if self.is_left_child(x, x_parent) {
            self.node_mut(x_parent).left = y;
        } else {
            self.node_mut(x_parent).right = y;
        }

        self.node_mut(y).left = x;
        self.node_mut(x).set_parent(y);

        // 回転後も部分木全体のキー数は同じ。下げた x だけを再計算する。
        self.update_size(x);
        self.node_mut(y).subtree_size = total;
    } // end of method

    /// 右回転
    /// x の左の子 y を上に持ち上げる
    #[inline(always)]
    fn rotate_right(&mut self, x: usize) {
        let total = self.node(x).subtree_size;
        let y: usize = self.node(x).left;
        if y == RB_MAP_FAST_NIL {
            return;
        }

        let y_right: usize = self.node(y).right;
        self.node_mut(x).left = y_right;
        if y_right != RB_MAP_FAST_NIL {
            self.node_mut(y_right).set_parent(x);
        }

        let x_parent: usize = self.node(x).parent();
        self.node_mut(y).set_parent(x_parent);

        if x_parent == RB_MAP_FAST_NIL {
            self.root = y;
        } else if self.is_left_child(x, x_parent) {
            self.node_mut(x_parent).left = y;
        } else {
            self.node_mut(x_parent).right = y;
        }

        self.node_mut(y).right = x;
        self.node_mut(x).set_parent(y);

        // 回転後も部分木全体のキー数は同じ。下げた x だけを再計算する。
        self.update_size(x);
        self.node_mut(y).subtree_size = total;
    } // end of method

    /// キーに対応するノード添字を探す
    /// 見つからなければRB_MAP_FAST_NIL
    #[inline(always)]
    fn find_node_index(&self, key: &K) -> usize {
        let mut current: usize = self.root;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Greater => {
                    current = node.right;
                }
                Ordering::Equal => {
                    return current;
                }
            }
        }
        return RB_MAP_FAST_NIL;
    } // end of method

    /// 一度の探索で、既存ノードか挿入先の親と方向を得る。
    #[inline(always)]
    fn insertion_site(&self, key: &K) -> Result<usize, (usize, bool)> {
        let mut index = self.root;
        let mut parent = RB_MAP_FAST_NIL;
        let mut left = false;
        while index != RB_MAP_FAST_NIL {
            let node = self.node(index);
            let order = (self.compare)(key, node.key());
            if order == Ordering::Equal {
                return Ok(index);
            }
            parent = index;
            left = order == Ordering::Less;
            index = if left { node.left } else { node.right };
        }
        Err((parent, left))
    }

    /// 探索と値の生成が済んだあとで木を変更する。回転前に祖先の集計を増やしておく。
    #[inline(always)]
    fn insert_at(&mut self, key: K, value: V, parent: usize, left: bool) -> usize {
        if parent == RB_MAP_FAST_NIL {
            let root = self.allocate_node(key, value, RBMapFastColor::Black, RB_MAP_FAST_NIL);
            self.root = root;
            self.first = root;
            self.last = root;
            self.count = 1;
            return root;
        }
        let index = self.allocate_node(key, value, RBMapFastColor::Red, parent);
        if left {
            self.node_mut(parent).left = index;
            if parent == self.first {
                self.first = index;
            }
        } else {
            self.node_mut(parent).right = index;
            if parent == self.last {
                self.last = index;
            }
        }
        self.count += 1;
        let mut ancestor = parent;
        while ancestor != RB_MAP_FAST_NIL {
            let node = self.node_mut(ancestor);
            node.subtree_size += 1;
            ancestor = node.parent();
        }
        self.fix_after_insert(index);
        index
    }

    #[inline(always)]
    fn add_new(&mut self, key: K, value: V) -> bool {
        let Err((parent, left)) = self.insertion_site(&key) else { return false };
        self.insert_at(key, value, parent, left);
        true
    }

    #[inline(always)]
    fn insert_or_replace(&mut self, key: K, value: V) -> Option<V> {
        match self.insertion_site(&key) {
            Ok(index) => Some(replace(self.node_mut(index).value_mut(), value)),
            Err((parent, left)) => {
                self.insert_at(key, value, parent, left);
                None
            }
        }
    }

    /// 挿入後の赤黒木修正
    #[inline(always)]
    fn fix_after_insert(&mut self, mut z: usize) {
        // 親が黒なら赤黒木の条件はこわれていないはず
        // 親が赤の間だけ、祖父と叔父を見ながら更新
        while self.is_red(self.node(z).parent()) {
            let parent: usize = self.node(z).parent();
            let grand_parent: usize = self.node(parent).parent();
            if grand_parent == RB_MAP_FAST_NIL {
                break;
            }

            // 親が祖父の左の子
            if self.node(grand_parent).left == parent {
                // 叔父は祖父の右の子
                let uncle: usize = self.node(grand_parent).right;

                // Case 1:
                // - 親と叔父がどちらも赤
                // - 親と叔父を黒, 祖父を赤に
                // - 赤黒木の違反を祖父に押し上げる
                if self.is_red(uncle) {
                    self.node_mut(parent).set_color(RBMapFastColor::Black);
                    if uncle != RB_MAP_FAST_NIL {
                        self.node_mut(uncle).set_color(RBMapFastColor::Black);
                    }

                    self.node_mut(grand_parent).set_color(RBMapFastColor::Red);

                    // 祖父が赤になったので、更に上で赤赤違反の可能性
                    z = grand_parent;
                } else {
                    // Case 2:
                    // 親は赤, 叔父は黒, zが親の子
                    // 折れ曲がり形なので、親を左回転して一直線に
                    if self.node(parent).right == z {
                        z = parent;
                        self.rotate_left(z);
                    }

                    // Case 3:
                    // 親は赤, 叔父は黒, zが親の左の子
                    // 親を黒, 祖父を赤にして, 祖父を右回転
                    let parent: usize = self.node(z).parent();
                    let grand_parent: usize = self.node(parent).parent();
                    self.node_mut(parent).set_color(RBMapFastColor::Black);
                    self.node_mut(grand_parent).set_color(RBMapFastColor::Red);
                    self.rotate_right(grand_parent);
                }
            } else {
                // 親が祖父の右の子である場合
                // 左右を反転した対称ケースを処理
                let uncle: usize = self.node(grand_parent).left;

                // Case 1の対称:
                // 親と祖父がどちらも赤
                if self.is_red(uncle) {
                    self.node_mut(parent).set_color(RBMapFastColor::Black);

                    if uncle != RB_MAP_FAST_NIL {
                        self.node_mut(uncle).set_color(RBMapFastColor::Black);
                    }

                    self.node_mut(grand_parent).set_color(RBMapFastColor::Red);
                    z = grand_parent;
                } else {
                    // Case 2の対称:
                    // zが親の左の子なら, 親を右回転して一直線形へ
                    if self.node(parent).left == z {
                        z = parent;
                        self.rotate_right(z);
                    }

                    // Case 3の対称:
                    // 親を黒, 祖父を赤, 祖父を左回転
                    let parent: usize = self.node(z).parent();
                    let grand_parent: usize = self.node(parent).parent();
                    self.node_mut(parent).set_color(RBMapFastColor::Black);
                    self.node_mut(grand_parent).set_color(RBMapFastColor::Red);
                    self.rotate_left(grand_parent);
                }
            }
        }

        // 赤黒木では根は必ず黒
        // 色反転で根が赤になる可能性も → 最後に必ず黒へ戻す
        if self.root != RB_MAP_FAST_NIL {
            self.node_mut(self.root).set_color(RBMapFastColor::Black);
        }
    } // end of method

    /// ノードを削除
    /// zは使用中ノードでなければならない
    /// この関数の最後でzのスロットをFreeにしてkey/valueをdrop
    #[inline(always)]
    fn remove_node(&mut self, z: usize) {
        // zが first または last だった場合に備えて、削除前に次ノードと前ノードを保存
        // 削除後に z は Free, その後に next_index や prev_index は呼べない
        let next_of_z: usize = if self.first == z { self.next_index(z) } else { RB_MAP_FAST_NIL };
        let prev_of_z: usize = if self.last == z { self.prev_index(z) } else { RB_MAP_FAST_NIL };

        // 実際に木から取り外されるノードをy
        // z の子が 0 or 1 個なら y == z
        // z の子が2個なら, 後継ノードyをzの位置へ移動
        let mut y: usize = z;

        // yが黒 → 削除によって黒の個数が不足する可能性
        // 削除前の色を保存
        let mut y_original_color: RBMapFastColor = self.node(y).color();

        // x : yが元いた位置に入ってくる子
        // xがRB_MAP_FAST_NILの場合でも, 黒不足がRB_MAP_FAST_NIL葉に乗るものとして扱う
        let x: usize;

        // xがRB_MAP_FAST_NILの場合, xから親をたどれない
        // xの親を別変数として保存
        let x_parent: usize;

        // xがRB_MAP_FAST_NIL → 親の左, 親の右 どちらにいたのか判定できない
        // 削除修正で兄弟判定用に
        let mut x_was_left_child = false;

        // subtree_size の更新を開始するノード
        let count_start_node: usize;

        let z_left: usize = self.node(z).left;
        let z_right: usize = self.node(z).right;

        if z_left == RB_MAP_FAST_NIL {
            // Case A:
            // zに左部分木がない
            // zを右の子に置き換える
            x = z_right;
            x_parent = self.node(z).parent();
            x_was_left_child = x_parent != RB_MAP_FAST_NIL && self.node(x_parent).left == z;

            // zの位置にz_rightを接続
            self.transplant(z, z_right);

            // zの親から上の部分木サイズが変わる
            count_start_node = x_parent;
        } else if z_right == RB_MAP_FAST_NIL {
            // Case B:
            // zに右部分木がない
            // zを左の子で置き換える
            x = z_left;
            x_parent = self.node(z).parent();
            x_was_left_child = x_parent != RB_MAP_FAST_NIL && self.node(x_parent).left == z;

            // zの位置にz_leftを接続
            self.transplant(z, z_left);

            // zの親から上の部分木サイズが変わる
            count_start_node = x_parent;
        } else {
            // Case C:
            // zに左右両方の子がある
            // zの右部分木の最小ノードを後継ノードyとして使う
            y = self.first_index(z_right);
            y_original_color = self.node(y).color();

            // yは右部分木の最小, 左の子は持たない
            // yを外した後, yの右の子 x が y の元位置へ入る
            x = self.node(y).right;

            // yを元の位置からはず前の親
            let old_y_parent: usize = self.node(y).parent();

            if old_y_parent == z {
                // yがzの直下の右の子である場合
                // xの親はzの位置に移動するyになる
                x_parent = y;
                x_was_left_child = false;

                if x != RB_MAP_FAST_NIL {
                    self.node_mut(x).set_parent(y);
                }
            } else {
                // yがzの右部分木のさらに下にある場合
                // yはold_y_parentの左の子として存在している
                x_parent = old_y_parent;
                x_was_left_child = true;

                // yの元位置をyの右の子で置き換える
                let y_right: usize = self.node(y).right;
                self.transplant(y, y_right);

                // yをzの位置へ移す準備として, zの右部分木をyの右へ接続
                self.node_mut(y).right = z_right;
                if z_right != RB_MAP_FAST_NIL {
                    self.node_mut(z_right).set_parent(y);
                }
            }

            // zの位置にyを接続
            self.transplant(z, y);

            // zの左部分木をyの左へ接続
            self.node_mut(y).left = z_left;
            if z_left != RB_MAP_FAST_NIL {
                self.node_mut(z_left).set_parent(y);
            }

            // yはzの位置を引き継ぐので, 色もzの色を引き継ぐ
            let z_color: RBMapFastColor = self.node(z).color();
            self.node_mut(y).set_color(z_color);

            // y を外した位置から上にたどれば、移動後の y も更新される。
            count_start_node = if old_y_parent == z { y } else { old_y_parent };
        }

        // ノード自体が1つ消えるので, キー数を減らす
        self.count -= 1;

        // 構造変化によるsubtree_sizeの変化を反映
        self.update_size_to_root(count_start_node);

        // 黒ノードを実際に取り外した場合, 黒の高さが崩れる可能性
        // xに黒不足が乗っているとみなして, 削除後修正
        if y_original_color == RBMapFastColor::Black {
            self.fix_after_remove(x, x_parent, x_was_left_child);
        }

        // first / last を削除した場合、削除前に保存した隣接ノードへ更新
        if self.first == z {
            self.first = next_of_z;
        }
        if self.last == z {
            self.last = prev_of_z;
        }

        // 木が空になった場合, ショートカット類も空に
        if self.root == RB_MAP_FAST_NIL {
            self.first = RB_MAP_FAST_NIL;
            self.last = RB_MAP_FAST_NIL;
            self.count = 0;
        }

        // 最後にzのスロットをFreeに
        // ここでzが持っていたkey/valueはdrop
        self.free_node(z);
    } // end of method

    /// u の位置を v で置き換える
    /// v が RB_MAP_FAST_NIL の場合, u の位置を空にする
    #[inline(always)]
    fn transplant(&mut self, u: usize, v: usize) {
        let parent: usize = self.node(u).parent();

        if parent == RB_MAP_FAST_NIL {
            self.root = v;
        } else if self.node(parent).left == u {
            self.node_mut(parent).left = v;
        } else {
            self.node_mut(parent).right = v;
        }

        if v != RB_MAP_FAST_NIL {
            self.node_mut(v).set_parent(parent);
        }
    } // end of method

    /// 削除後の赤黒木修正
    /// x が RB_MAP_FAST_NIL の場合でも, その仮想null葉の親と左右位置を受け取る
    /// 黒ノードの削除で不足した黒を, 回転と色変更で解消
    #[inline(always)]
    fn fix_after_remove(&mut self, mut x: usize, mut parent: usize, mut x_was_left_child: bool) {
        // xが根に到達する or xが赤になるまで黒を上に押し上げる
        // RB_MAP_FAST_NILは黒ノード
        while x != self.root && self.is_black(x) {
            // xがRB_MAP_FAST_NILなら, parentがないと兄弟を決められない
            // parentがRB_MAP_FAST_NILなら修正を続けられないので終了
            if parent == RB_MAP_FAST_NIL {
                break;
            }

            // xが親の左側?
            // xがRB_MAP_FAST_NILなら, 削除前に保存した x_was_left_child
            let is_left: bool = if x != RB_MAP_FAST_NIL { self.node(parent).left == x } else { x_was_left_child };

            if is_left {
                // xが左側になる場合, 兄弟はparentの右の子
                let mut sibling: usize = self.node(parent).right;

                // Case 1:
                // 兄弟が赤
                // 兄弟を黒, 親を赤に左回転すると, 兄弟が黒のケースに変換できる
                if self.is_red(sibling) {
                    self.node_mut(sibling).set_color(RBMapFastColor::Black);
                    self.node_mut(parent).set_color(RBMapFastColor::Red);
                    self.rotate_left(parent);

                    // 回転後, xの新しい兄弟を取り直す
                    sibling = self.node(parent).right;
                }

                // 兄弟の左右の子を取得
                // 兄弟がRB_MAP_FAST_NILの場合, その子もRB_MAP_FAST_NIL
                let sibling_left: usize =
                    if sibling == RB_MAP_FAST_NIL { RB_MAP_FAST_NIL } else { self.node(sibling).left };
                let sibling_right: usize =
                    if sibling == RB_MAP_FAST_NIL { RB_MAP_FAST_NIL } else { self.node(sibling).right };

                if self.is_black(sibling_left) && self.is_black(sibling_right) {
                    // Case 2:
                    // 兄弟も兄弟の子も黒
                    // 兄弟を赤にして, 黒不足を parent へ押し上げる
                    if sibling != RB_MAP_FAST_NIL {
                        self.node_mut(sibling).set_color(RBMapFastColor::Red);
                    }

                    x = parent;
                    parent = self.node(parent).parent();
                    x_was_left_child = parent != RB_MAP_FAST_NIL && self.node(parent).left == x;
                } else {
                    // Case 3:
                    // 兄弟は黒, 近い子が赤, 遠い子が黒
                    // 兄弟を右回転して Case4: に変換
                    if self.is_black(sibling_right) {
                        if sibling != RB_MAP_FAST_NIL {
                            let left: usize = self.node(sibling).left;
                            if left != RB_MAP_FAST_NIL {
                                self.node_mut(left).set_color(RBMapFastColor::Black);
                            }

                            self.node_mut(sibling).set_color(RBMapFastColor::Red);
                            self.rotate_right(sibling);
                        }
                        sibling = self.node(parent).right;
                    }

                    // Case 4:
                    // 兄弟は黒, 遠い子が赤
                    // 親の色を兄弟へ渡し, 親と遠い子を黒にして左回転
                    if sibling != RB_MAP_FAST_NIL {
                        let parent_color: RBMapFastColor = self.node(parent).color();
                        self.node_mut(sibling).set_color(parent_color);
                    }

                    self.node_mut(parent).set_color(RBMapFastColor::Black);

                    if sibling != RB_MAP_FAST_NIL {
                        let right: usize = self.node(sibling).right;
                        if right != RB_MAP_FAST_NIL {
                            self.node_mut(right).set_color(RBMapFastColor::Black);
                        }
                    }

                    self.rotate_left(parent);

                    // 黒不足は解消, ループを終えるための root を入れる
                    x = self.root;
                    parent = RB_MAP_FAST_NIL;
                }
            } else {
                // xが右側にある場合
                // 左右を反転した対称ケースを処理
                let mut sibling: usize = self.node(parent).left;

                // Case 1の対称:
                // 兄弟が赤なら, 兄弟を黒, 親を赤にして右回転
                if self.is_red(sibling) {
                    self.node_mut(sibling).set_color(RBMapFastColor::Black);
                    self.node_mut(parent).set_color(RBMapFastColor::Red);
                    self.rotate_right(parent);
                    sibling = self.node(parent).left;
                }

                // 兄弟の左右の子を取得
                let sibling_left: usize =
                    if sibling == RB_MAP_FAST_NIL { RB_MAP_FAST_NIL } else { self.node(sibling).left };
                let sibling_right: usize =
                    if sibling == RB_MAP_FAST_NIL { RB_MAP_FAST_NIL } else { self.node(sibling).right };

                if self.is_black(sibling_left) && self.is_black(sibling_right) {
                    // Case 2の対称:
                    // 兄弟と兄弟の子が黒なら, 兄弟を赤にして黒不足を parent へ押し上げる
                    if sibling != RB_MAP_FAST_NIL {
                        self.node_mut(sibling).set_color(RBMapFastColor::Red);
                    }

                    x = parent;
                    parent = self.node(parent).parent();
                    x_was_left_child = parent != RB_MAP_FAST_NIL && self.node(parent).left == x;
                } else {
                    // Case 3の対称:
                    // 近い子が赤, 遠い子が黒なら, 兄弟を左回転して Case4 へ変換
                    if self.is_black(sibling_left) {
                        if sibling != RB_MAP_FAST_NIL {
                            let right: usize = self.node(sibling).right;
                            if right != RB_MAP_FAST_NIL {
                                self.node_mut(right).set_color(RBMapFastColor::Black);
                            }

                            self.node_mut(sibling).set_color(RBMapFastColor::Red);
                            self.rotate_left(sibling);
                        }

                        sibling = self.node(parent).left;
                    }

                    // Case 4の対称:
                    // 親の色を兄弟へ渡し, 親と遠い子を黒にして右回転
                    if sibling != RB_MAP_FAST_NIL {
                        let parent_color: RBMapFastColor = self.node(parent).color();
                        self.node_mut(sibling).set_color(parent_color);
                    }

                    self.node_mut(parent).set_color(RBMapFastColor::Black);

                    if sibling != RB_MAP_FAST_NIL {
                        let left: usize = self.node(sibling).left;
                        if left != RB_MAP_FAST_NIL {
                            self.node_mut(left).set_color(RBMapFastColor::Black);
                        }
                    }

                    self.rotate_right(parent);

                    // 黒不足は解消したので, ループを終えるための root を入れる
                    x = self.root;
                    parent = RB_MAP_FAST_NIL;
                }
            }
        }

        // xが赤だった場合は, 黒にすることで不足分を吸収
        if x != RB_MAP_FAST_NIL {
            self.node_mut(x).set_color(RBMapFastColor::Black);
        }

        // 根は常に黒
        if self.root != RB_MAP_FAST_NIL {
            self.node_mut(self.root).set_color(RBMapFastColor::Black);
        }
    } // end of method

    /// 指定部分木の最小ノード添字を返す
    /// indexがRB_MAP_FAST_NILの場合はRB_MAP_FAST_NIL
    #[inline(always)]
    fn first_index(&self, mut index: usize) -> usize {
        if index == RB_MAP_FAST_NIL {
            return RB_MAP_FAST_NIL;
        }

        while self.node(index).left != RB_MAP_FAST_NIL {
            index = self.node(index).left;
        }
        return index;
    } // end of method

    /// 指定部分木の最大ノード添字を返す
    /// indexがRB_MAP_FAST_NILの場合はRB_MAP_FAST_NIL
    #[inline(always)]
    fn last_index(&self, mut index: usize) -> usize {
        if index == RB_MAP_FAST_NIL {
            return RB_MAP_FAST_NIL;
        }

        while self.node(index).right != RB_MAP_FAST_NIL {
            index = self.node(index).right;
        }
        return index;
    } // end of method

    /// 中間順で次のノード添字を返す
    /// 存在しなければ RB_MAP_FAST_NIL
    #[inline(always)]
    fn next_index(&self, index: usize) -> usize {
        let right: usize = self.node(index).right;
        if right != RB_MAP_FAST_NIL {
            return self.first_index(right);
        }

        let mut current: usize = index;
        let mut parent: usize = self.node(current).parent();

        while parent != RB_MAP_FAST_NIL {
            if self.node(parent).left == current {
                return parent;
            }

            current = parent;
            parent = self.node(current).parent();
        }

        return RB_MAP_FAST_NIL;
    } // end of method

    /// 中間順で前のノード添字を返す
    /// 存在しなければ RB_MAP_FAST_NIL
    #[inline(always)]
    fn prev_index(&self, index: usize) -> usize {
        let left: usize = self.node(index).left;
        if left != RB_MAP_FAST_NIL {
            return self.last_index(left);
        }

        let mut current: usize = index;
        let mut parent: usize = self.node(current).parent();

        while parent != RB_MAP_FAST_NIL {
            if self.node(parent).right == current {
                return parent;
            }

            current = parent;
            parent = self.node(current).parent();
        }

        return RB_MAP_FAST_NIL;
    } // end of method

    /// lower_boundの添字版
    /// 見つからなければRB_MAP_FAST_NIL
    #[inline(always)]
    fn lower_bound_index(&self, key: &K) -> usize {
        let mut current: usize = self.root;
        let mut candidate: usize = RB_MAP_FAST_NIL;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less | Ordering::Equal => {
                    candidate = current;
                    current = node.left;
                }
                Ordering::Greater => {
                    current = node.right;
                }
            }
        }

        return candidate;
    } // end of method

    /// upper_boundの添字版
    /// 見つからなければRB_MAP_FAST_NIL
    #[inline(always)]
    fn upper_bound_index(&self, key: &K) -> usize {
        let mut current: usize = self.root;
        let mut candidate: usize = RB_MAP_FAST_NIL;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    candidate = current;
                    current = node.left;
                }
                Ordering::Equal | Ordering::Greater => {
                    current = node.right;
                }
            }
        }

        return candidate;
    } // end of method

    /// key未満の最大ノード添字を返す
    /// 見つからなければRB_MAP_FAST_NIL
    #[inline(always)]
    fn less_than_max_index(&self, key: &K) -> usize {
        let mut current: usize = self.root;
        let mut candidate: usize = RB_MAP_FAST_NIL;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less | Ordering::Equal => {
                    current = node.left;
                }
                Ordering::Greater => {
                    candidate = current;
                    current = node.right;
                }
            }
        }
        return candidate;
    } // end of method

    /// key以下の最大の添字を返す
    /// 見つからなければRB_MAP_FAST_NIL
    #[inline(always)]
    fn less_than_or_equal_max_index(&self, key: &K) -> usize {
        let mut current: usize = self.root;
        let mut candidate: usize = RB_MAP_FAST_NIL;

        while current != RB_MAP_FAST_NIL {
            let node: &RBMapFastNode<K, V> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Equal | Ordering::Greater => {
                    candidate = current;
                    current = node.right;
                }
            }
        }
        return candidate;
    } // end of method
} // end of impl RBTreeSortedDictionaryFast<K,V,F>

impl<K, V> RBTreeSortedDictionaryFast<K, V, fn(&K, &K) -> Ordering>
where
    K: Ord,
{
    /// Ordのcmpを使って空の木を作る
    #[inline(always)]
    pub fn new() -> Self {
        fn compare_ord<K>(left: &K, right: &K) -> Ordering
        where
            K: Ord,
        {
            return left.cmp(right);
        }

        return Self::with_compare(compare_ord::<K>);
    } // end of method

    /// Ordのcmpを使って,容量を予約した空の木を作る
    #[inline(always)]
    pub fn with_capacity(capacity: usize) -> Self {
        fn compare_ord<K>(left: &K, right: &K) -> Ordering
        where
            K: Ord,
        {
            return left.cmp(right);
        }

        return Self::with_capacity_and_compare(capacity, compare_ord::<K>);
    } // end of method
} // end of impl RBTreeSortedDictionaryFast

impl<K, V> Default for RBTreeSortedDictionaryFast<K, V, fn(&K, &K) -> Ordering>
where
    K: Ord,
{
    /// DefaultではOrdのcmp
    #[inline(always)]
    fn default() -> Self {
        return Self::new();
    } // end of method
} // end of impl Default for RBTreeSortedDictionaryFast

#[cfg(test)]
mod red_black_sorted_map_fast_invariants {
    use super::{OrdRBTreeMapFast, RB_MAP_FAST_NIL, RBMapFastColor};

    fn check(map: &OrdRBTreeMapFast<i32, i32>, i: usize, parent: usize, seen: &mut [bool]) -> (usize, usize) {
        if i == RB_MAP_FAST_NIL {
            return (0, 1);
        }
        assert!(!std::mem::replace(&mut seen[i], true), "木の中でリンクが重複");
        let node = map.node(i);
        assert!(node.entry.is_some());
        assert_eq!(node.parent(), parent);
        let red = node.color() == RBMapFastColor::Red;
        if red {
            assert!(map.is_black(node.left) && map.is_black(node.right));
        }
        let (lc, lh) = check(map, node.left, i, seen);
        let (rc, rh) = check(map, node.right, i, seen);
        assert_eq!(lh, rh);
        assert_eq!(node.subtree_size, lc + 1 + rc);
        (node.subtree_size, lh + usize::from(!red))
    }

    #[test]
    fn rotations_preserve_sizes_colors_and_reusable_slots() {
        let mut map = OrdRBTreeMapFast::new();
        let mut seed = 0x2721_bc93_u32;
        for step in 0..6000 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let x = (seed % 523) as i32;
            if step < 500 {
                map.insert(step, step);
            } else if seed & 1 != 0 {
                *map.get_or_insert(x, x) = step;
            } else {
                map.remove(&x);
            }
            let nil = map.node(RB_MAP_FAST_NIL);
            assert!(nil.entry.is_none() && nil.color() == RBMapFastColor::Black);
            assert_eq!(nil.subtree_size, 0);
            assert!(map.is_black(map.root));
            let mut seen = vec![false; map.nodes.len()];
            assert_eq!(check(&map, map.root, RB_MAP_FAST_NIL, &mut seen).0, map.count());
            let mut free = 0;
            let mut i = map.free_head;
            while i != RB_MAP_FAST_NIL {
                assert!(!std::mem::replace(&mut seen[i], true));
                assert!(map.node(i).entry.is_none());
                i = map.node(i).parent();
                free += 1;
            }
            assert_eq!(free, map.free_slot_count());
            assert!(seen[1..].iter().all(|&x| x));
        }
    }
}
