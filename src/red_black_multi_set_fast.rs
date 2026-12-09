// 赤黒木 MultiSet（高速版）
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
//                                   赤黒木 MultiSet（高速版）
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/9a4fd5b0ec3e19b5/src/red_black_multi_set_fast.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/621a88eeea77c8d8aaccdb3bafe1e99b3dec5d1c/src/red_black_multi_set_fast.rs

/// 添字0は、黒で部分木サイズが0の番兵。使用中・空きスロットのどちらにも数えない。
const RB_FAST_NIL: usize = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RBFastColor {
    Black = 0,
    Red = 1,
}

struct RBTreeFastNode<T> {
    key: Option<T>,
    node_count: usize,
    subtree_size: usize,
    unique_size: usize,
    left: usize,
    right: usize,
    // 下位1ビットは色、残りは親の添字。空きノードでは次の空き添字を入れる。
    // ノードは非ゼロサイズで Vec の領域は isize::MAX バイト以下のため、
    // 添字を1ビット左シフトしても usize に収まる。
    parent_and_color: usize,
}

impl<T> RBTreeFastNode<T> {
    #[inline(always)]
    fn new(key: T, color: RBFastColor, parent: usize, count: usize) -> Self {
        Self {
            key: Some(key),
            node_count: count,
            subtree_size: count,
            unique_size: 1,
            left: RB_FAST_NIL,
            right: RB_FAST_NIL,
            parent_and_color: (parent << 1) | color as usize,
        }
    }

    fn sentinel() -> Self {
        Self {
            key: None,
            node_count: 0,
            subtree_size: 0,
            unique_size: 0,
            left: RB_FAST_NIL,
            right: RB_FAST_NIL,
            parent_and_color: 0,
        }
    }

    #[inline(always)]
    fn key(&self) -> &T {
        self.key.as_ref().expect("使用中のノードにキーがありません")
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
    fn color(&self) -> RBFastColor {
        if self.parent_and_color & 1 == 0 { RBFastColor::Black } else { RBFastColor::Red }
    }

    #[inline(always)]
    fn set_color(&mut self, color: RBFastColor) {
        self.parent_and_color = (self.parent_and_color & !1) | color as usize;
    }
}

/// 標準の Ord 比較を使う赤黒木 MultiSet。
/// これを使うと比較関数を明示せずに `OrdRBTreeMultiSetFast::<T>::new()` で作れる。
pub type OrdRBTreeMultiSetFast<T> = RBTreeMultiSetFast<T, fn(&T, &T) -> Ordering>;

/// 重複可の赤黒木
///
/// - 追加/削除/検索 : O(logN)
/// - LowerBound / UpperBound : O(logN)
/// - 0-indexedでK番目取得 : O(logN)
/// - 同じキーは 1ノードにまとめて node_count で管理
/// - 比較関数がEqualで返したものを等価なキーとして扱う
pub struct RBTreeMultiSetFast<T, F>
where
    F: Fn(&T, &T) -> Ordering,
{
    /// 木の根
    root: usize,

    /// 最小ノード, 空木ならRB_FAST_NIL
    first: usize,

    /// 最大ノード, 空木ならRB_FAST_NIL
    last: usize,

    /// 異なるキーの個数
    unique_count: usize,

    /// 番兵・使用中・空きの各スロットを並べる。削除しても他の添字は保持する。
    nodes: Vec<RBTreeFastNode<T>>,

    /// 空きスロットの先頭, 空きがなければRB_FAST_NIL
    free_head: usize,

    /// 空きスロット数
    /// 統計用, 探索や更新の本体には使用しない
    free_count: usize,

    /// 比較関数
    /// compare(a, b) == Ordering::Less → a は bより左側
    /// compare(a, b) == Ordering::Equal → MultiSet上は同じキーとして扱う
    compare: F,
} // end of struct

impl<T, F> RBTreeMultiSetFast<T, F>
where
    F: Fn(&T, &T) -> Ordering,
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
        nodes.push(RBTreeFastNode::sentinel());
        return Self {
            root: RB_FAST_NIL,
            first: RB_FAST_NIL,
            last: RB_FAST_NIL,
            unique_count: 0,
            nodes,
            free_head: RB_FAST_NIL,
            free_count: 0,
            compare,
        };
    } // end of method

    /// 重複を含む総要素数を返す
    #[inline(always)]
    pub fn count(&self) -> usize {
        return self.subtree_size_of(self.root);
    } // end of method

    /// 異なるキーの個数を返す
    #[inline(always)]
    pub fn unique_count(&self) -> usize {
        return self.unique_count;
    } // end of method

    /// rootの unique_size から異なるキーの個数を返す
    /// 基本的には unique_count() と同じ値になる
    #[inline(always)]
    pub fn unique_count_by_tree(&self) -> usize {
        return self.unique_size_of(self.root);
    } // end of method

    /// 木が空かどうかを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.root == RB_FAST_NIL;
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

    ///空きスロット数を返す
    #[inline(always)]
    pub fn free_slot_count(&self) -> usize {
        return self.free_count;
    } // end of method

    /// 最小キーを返す
    #[inline(always)]
    pub fn first(&self) -> Option<&T> {
        if self.first == RB_FAST_NIL {
            return None;
        }
        return Some(self.node(self.first).key());
    } // end of method

    /// 最大キーを返す
    pub fn last(&self) -> Option<&T> {
        if self.last == RB_FAST_NIL {
            return None;
        }
        return Some(self.node(self.last).key());
    } // end of method

    /// 最小キーの個数を返す
    #[inline(always)]
    pub fn first_count(&self) -> usize {
        if self.first == RB_FAST_NIL {
            return 0;
        }
        return self.node(self.first).node_count;
    } // end of method

    /// 最大キーの個数を返す
    pub fn last_count(&self) -> usize {
        if self.last == RB_FAST_NIL {
            return 0;
        }
        return self.node(self.last).node_count;
    } // end of method

    /// キーを1個追加
    #[inline(always)]
    pub fn add(&mut self, key: T) {
        self.add_count(key, 1);
    } // end of method

    /// キーを複数個追加する
    #[inline(always)]
    pub fn add_count(&mut self, key: T, count: usize) {
        if count == 0 {
            return;
        }

        assert!(self.count().checked_add(count).is_some(), "MultiSetの総要素数がusizeを超えます");
        self.insert(key, count);
    } // end of method

    /// キーを1個削除
    /// 1個以上削除できたらtrue, 存在しなければfalse
    #[inline(always)]
    pub fn remove(&mut self, key: &T) -> bool {
        return self.remove_count(key, 1);
    } // end of method

    /// キーを複数個削除
    /// countが現在個数以上なら, そのキーのノードを丸ごと削除
    #[inline(always)]
    pub fn remove_count(&mut self, key: &T, count: usize) -> bool {
        if count == 0 {
            return false;
        }

        let z: usize = self.find_node_index(key);
        if z == RB_FAST_NIL {
            return false;
        }

        let current_count: usize = self.node(z).node_count;
        if count < current_count {
            self.node_mut(z).node_count -= count;
            let mut index = z;
            while index != RB_FAST_NIL {
                let node = self.node_mut(index);
                node.subtree_size -= count;
                index = node.parent();
            }
            return true;
        }

        self.remove_node(z);
        return true;
    } // end of method

    /// キーをの要素を全て削除
    #[inline(always)]
    pub fn remove_all(&mut self, key: &T) -> bool {
        let z = self.find_node_index(key);
        if z == RB_FAST_NIL {
            return false;
        }

        self.remove_node(z);
        return true;
    } // end of method

    /// キーが存在するかを返す
    #[inline(always)]
    pub fn contains(&self, key: &T) -> bool {
        return self.find_node_index(key) != RB_FAST_NIL;
    } // end of method

    /// キーの個数を返す
    #[inline(always)]
    pub fn count_of(&self, key: &T) -> usize {
        let index: usize = self.find_node_index(key);
        if index == RB_FAST_NIL {
            return 0;
        }

        return self.node(index).node_count;
    } // end of method

    /// キーが存在するなら, 木の中に保存されているキーへの参照を返す
    /// 比較関数では等価でも, 値として完全一致しない型を使う場合に便利かも
    #[inline(always)]
    pub fn get(&self, key: &T) -> Option<&T> {
        let index: usize = self.find_node_index(key);
        if index == RB_FAST_NIL {
            return None;
        }
        return Some(self.node(index).key());
    } // end of method

    /// 0-indexedでindex番目のキーを返す
    /// 重複要素も1個ずつ数える
    #[inline(always)]
    pub fn get_at(&self, mut index: usize) -> Option<&T> {
        if self.count() <= index {
            return None;
        }

        let mut current: usize = self.root;
        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            let left_size: usize = self.subtree_size_of(node.left);

            if index < left_size {
                current = node.left;
                continue;
            }

            index -= left_size;

            if index < node.node_count {
                return Some(node.key());
            }

            index -= node.node_count;
            current = node.right;
        }

        return None;
    } // end of method

    /// 0-indexedで, index番目のユニークキーを返す
    /// 重複個数は無視, 同じキーは1つとしてカウント
    #[inline(always)]
    pub fn get_unique_at(&self, mut index: usize) -> Option<&T> {
        if self.unique_count <= index {
            return None;
        }

        let mut current: usize = self.root;
        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            let left_unique_size: usize = self.unique_size_of(node.left);

            if index < left_unique_size {
                current = node.left;
                continue;
            }

            index -= left_unique_size;
            if index == 0 {
                return Some(node.key());
            }

            index -= 1;
            current = node.right;
        }
        return None;
    } // end of method

    /// key以上の最小キーを返す
    #[inline(always)]
    pub fn lower_bound(&self, key: &T) -> Option<&T> {
        let index: usize = self.lower_bound_index(key);
        if index == RB_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// keyより大きい最小のキーを返す
    #[inline(always)]
    pub fn upper_bound(&self, key: &T) -> Option<&T> {
        let index: usize = self.upper_bound_index(key);
        if index == RB_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// key未満の最大のキーを返す
    #[inline(always)]
    pub fn less_than_max(&self, key: &T) -> Option<&T> {
        let index: usize = self.less_than_max_index(key);
        if index == RB_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// key以下の最大キーを返す
    #[inline(always)]
    pub fn less_than_or_equal_max(&self, key: &T) -> Option<&T> {
        let index: usize = self.less_than_or_equal_max_index(key);
        if index == RB_FAST_NIL {
            return None;
        }

        return Some(self.node(index).key());
    } // end of method

    /// key未満の要素数を返す
    /// 重複もすべて数える
    #[inline(always)]
    pub fn count_less_than(&self, key: &T) -> usize {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less | Ordering::Equal => {
                    current = node.left;
                }
                Ordering::Greater => {
                    answer += self.subtree_size_of(node.left);
                    answer += node.node_count;
                    current = node.right;
                }
            }
        }
        return answer;
    } // end of method

    /// key以下の要素数を返す
    /// 重複も全て数える
    #[inline(always)]
    pub fn count_less_than_or_equal(&self, key: &T) -> usize {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Equal | Ordering::Greater => {
                    answer += self.subtree_size_of(node.left);
                    answer += node.node_count;
                    current = node.right;
                }
            }
        }
        return answer;
    } // end of method

    /// key未満のユニークキー数を返す
    /// keyを挿入するとしたら,ユニークキー列の何番目に入るか
    #[inline(always)]
    pub fn count_unique_less_than(&self, key: &T) -> usize {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less | Ordering::Equal => {
                    current = node.left;
                }
                Ordering::Greater => {
                    answer += self.unique_size_of(node.left);
                    answer += 1;
                    current = node.right;
                }
            }
        }
        return answer;
    } // end of method

    /// key以下のユニークキー数を返す
    #[inline(always)]
    pub fn count_unique_less_than_or_equal(&self, key: &T) -> usize {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Equal | Ordering::Greater => {
                    answer += self.unique_size_of(node.left);
                    answer += 1;
                    current = node.right;
                }
            }
        }

        return answer;
    } // end of method

    /// keyがユニークキー列の何番目かを返す
    /// 0-indexed
    /// keyが存在しなければNone
    #[inline(always)]
    pub fn unique_index_of(&self, key: &T) -> Option<usize> {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Greater => {
                    answer += self.unique_size_of(node.left);
                    answer += 1;
                    current = node.right;
                }
                Ordering::Equal => {
                    answer += self.unique_size_of(node.left);
                    return Some(answer);
                }
            }
        }
        return None;
    } // end of method

    /// keyが重複込みの要素列の何番目から始まるかを返す
    /// 0-indexed
    /// keyが存在しなければNone
    #[inline(always)]
    pub fn index_of(&self, key: &T) -> Option<usize> {
        self.find_index_and_count(key).map(|(index, _)| index)
    }

    #[inline(always)]
    fn find_index_and_count(&self, key: &T) -> Option<(usize, usize)> {
        let mut answer: usize = 0;
        let mut current: usize = self.root;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            match (self.compare)(key, node.key()) {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Greater => {
                    answer += self.subtree_size_of(node.left);
                    answer += node.node_count;
                    current = node.right;
                }
                Ordering::Equal => {
                    answer += self.subtree_size_of(node.left);
                    return Some((answer, node.node_count));
                }
            }
        }
        return None;
    } // end of method

    /// keyが重複込みの要素列で占める半開区間を返す
    /// 0-indexedの [left, right) として返す
    /// keyが存在しなければNone
    #[inline(always)]
    pub fn index_range_of(&self, key: &T) -> Option<(usize, usize)> {
        let (left, count) = self.find_index_and_count(key)?;
        let right = left + count;
        return Some((left, right));
    } // end of method

    /// 昇順に並んだキーを返す
    /// 重複キーは重複個数分だけ入る
    /// 大量データで毎回呼ぶとVecを作るので必要な場面だけで
    #[inline(always)]
    pub fn keys(&self) -> Vec<&T> {
        let mut result: Vec<&T> = Vec::with_capacity(self.count());
        let mut current: usize = self.first;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
            for _ in 0..node.node_count {
                result.push(node.key());
            }
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// 昇順に並んだユニークキーを返す
    #[inline(always)]
    pub fn unique_keys(&self) -> Vec<&T> {
        let mut result: Vec<&T> = Vec::with_capacity(self.unique_count);
        let mut current: usize = self.first;

        while current != RB_FAST_NIL {
            result.push(self.node(current).key());
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// 木を空にする
    /// 全てのkeyをdrop, 空きスロットも消す
    #[inline(always)]
    pub fn clear(&mut self) {
        self.root = RB_FAST_NIL;
        self.first = RB_FAST_NIL;
        self.last = RB_FAST_NIL;
        self.unique_count = 0;
        self.free_head = RB_FAST_NIL;
        self.free_count = 0;
        self.nodes.truncate(1);
    } // end of method

    /// Vecのcapacityを返す
    #[inline(always)]
    pub fn capacity(&self) -> usize {
        return self.nodes.capacity() - 1;
    } // end of method

    /// 追加される可能性があるユニークキー数だけ容量を予約
    #[inline(always)]
    pub fn reserve_slots(&mut self, additional: usize) {
        self.nodes.reserve(additional);
    } // end of method

    /// [left_key, right_key] に含まれるキーを昇順で返す
    /// MultiSetなので, 重複キーは重複個数分だけ返す
    #[inline(always)]
    pub fn range_keys(&self, left_key: &T, right_key: &T) -> Vec<&T> {
        let mut result: Vec<&T> = Vec::new();

        // left_key以上の最初のノードから
        let mut current: usize = self.lower_bound_index(left_key);

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);

            // node.keyがright_keyを超えたら区間外
            if (self.compare)(node.key(), right_key) == Ordering::Greater {
                break;
            }

            // MutilSetなので, 同じキーをnoe_count個だけ出力対称に
            for _ in 0..node.node_count {
                result.push(node.key());
            }
            // 中間順で次のノードへ
            current = self.next_index(current);
        }
        return result;
    } // end of method

    /// [left_key, right_key] に含まれるユニークキーを昇順で返す
    #[inline(always)]
    pub fn range_unique_keys(&self, left_key: &T, right_key: &T) -> Vec<&T> {
        let mut result: Vec<&T> = Vec::new();

        // left_key以上の最初のノードから
        let mut current: usize = self.lower_bound_index(left_key);

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);

            // node.keyがright_keyを超えたら区間外
            if (self.compare)(node.key(), right_key) == Ordering::Greater {
                break;
            }

            // ユニークキー列挙なので1回のみ
            result.push(node.key());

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
    fn node(&self, index: usize) -> &RBTreeFastNode<T> {
        &self.nodes[index]
    }

    #[inline(always)]
    fn node_mut(&mut self, index: usize) -> &mut RBTreeFastNode<T> {
        debug_assert_ne!(index, RB_FAST_NIL);
        &mut self.nodes[index]
    }

    #[inline(always)]
    fn allocate_node(&mut self, key: T, color: RBFastColor, parent: usize, count: usize) -> usize {
        let node = RBTreeFastNode::new(key, color, parent, count);
        let index = self.free_head;
        if index != RB_FAST_NIL {
            debug_assert!(self.nodes[index].key.is_none());
            self.free_head = self.nodes[index].parent();
            self.free_count -= 1;
            self.nodes[index] = node;
            return index;
        }
        let index = self.nodes.len();
        self.nodes.push(node);
        index
    }

    /// 木から外したノードをフリーリストへ戻す。キーの Drop より先にリストを更新する。
    #[inline(always)]
    fn free_node(&mut self, index: usize) {
        let next = self.free_head;
        let node = self.node_mut(index);
        let key = node.key.take();
        debug_assert!(key.is_some());
        node.parent_and_color = next << 1;
        self.free_head = index;
        self.free_count += 1;
        drop(key);
    }

    /// ノードの色を返す
    /// RB_FAST_NILは葉なので黒
    #[inline(always)]
    fn color_of(&self, index: usize) -> RBFastColor {
        return self.node(index).color();
    } // end of method

    /// ノードが赤？
    #[inline(always)]
    fn is_red(&self, index: usize) -> bool {
        return self.color_of(index) == RBFastColor::Red;
    } // end of method

    /// ノードが黒？
    #[inline(always)]
    fn is_black(&self, index: usize) -> bool {
        return self.color_of(index) == RBFastColor::Black;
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
    /// RB_FAST_NILは空部分木なので0
    #[inline(always)]
    fn subtree_size_of(&self, index: usize) -> usize {
        return self.node(index).subtree_size;
    } // end of method

    /// 部分木のユニークキーの数を返す
    /// RB_FAST_NILは空部分木なので0
    #[inline(always)]
    fn unique_size_of(&self, index: usize) -> usize {
        return self.node(index).unique_size;
    } // end of method

    /// ノードの部分木サイズを再計算
    ///  - subtree_size : 重複込みの要素数
    ///  - unique_size : ユニークキーの数
    #[inline(always)]
    fn update_size(&mut self, index: usize) {
        if index == RB_FAST_NIL {
            return;
        }

        let node = self.node(index);
        let left = self.node(node.left);
        let right = self.node(node.right);
        let total = node.node_count + left.subtree_size + right.subtree_size;
        let unique = 1 + left.unique_size + right.unique_size;
        let node = self.node_mut(index);
        node.subtree_size = total;
        node.unique_size = unique;
    } // end of method

    /// 指定ノードから根まで部分木サイズを再計算
    #[inline(always)]
    fn update_size_to_root(&mut self, mut index: usize) {
        while index != RB_FAST_NIL {
            self.update_size(index);
            index = self.node(index).parent();
        }
    } // end of method

    /// 左回転
    /// x の右の子 y を上に持ち上げる
    #[inline(always)]
    fn rotate_left(&mut self, x: usize) {
        let (total, unique) = (self.node(x).subtree_size, self.node(x).unique_size);
        let y: usize = self.node(x).right;
        if y == RB_FAST_NIL {
            return;
        }

        let y_left: usize = self.node(y).left;
        self.node_mut(x).right = y_left;
        if y_left != RB_FAST_NIL {
            self.node_mut(y_left).set_parent(x);
        }

        let x_parent: usize = self.node(x).parent();
        self.node_mut(y).set_parent(x_parent);

        if x_parent == RB_FAST_NIL {
            self.root = y;
        } else if self.is_left_child(x, x_parent) {
            self.node_mut(x_parent).left = y;
        } else {
            self.node_mut(x_parent).right = y;
        }

        self.node_mut(y).left = x;
        self.node_mut(x).set_parent(y);

        // 回転でこの部分木の構成要素は変わらず、根だけが x から y に変わる。
        self.update_size(x);
        let node = self.node_mut(y);
        node.subtree_size = total;
        node.unique_size = unique;
    } // end of method

    /// 右回転
    /// x の左の子 y を上に持ち上げる
    #[inline(always)]
    fn rotate_right(&mut self, x: usize) {
        let (total, unique) = (self.node(x).subtree_size, self.node(x).unique_size);
        let y: usize = self.node(x).left;
        if y == RB_FAST_NIL {
            return;
        }

        let y_right: usize = self.node(y).right;
        self.node_mut(x).left = y_right;
        if y_right != RB_FAST_NIL {
            self.node_mut(y_right).set_parent(x);
        }

        let x_parent: usize = self.node(x).parent();
        self.node_mut(y).set_parent(x_parent);

        if x_parent == RB_FAST_NIL {
            self.root = y;
        } else if self.is_left_child(x, x_parent) {
            self.node_mut(x_parent).left = y;
        } else {
            self.node_mut(x_parent).right = y;
        }

        self.node_mut(y).right = x;
        self.node_mut(x).set_parent(y);

        // 回転でこの部分木の構成要素は変わらず、根だけが x から y に変わる。
        self.update_size(x);
        let node = self.node_mut(y);
        node.subtree_size = total;
        node.unique_size = unique;
    } // end of method

    /// キーに対応するノード添字を探す
    /// 見つからなければRB_FAST_NIL
    #[inline(always)]
    fn find_node_index(&self, key: &T) -> usize {
        let mut current: usize = self.root;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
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
        return RB_FAST_NIL;
    } // end of method

    /// 挿入本体
    #[inline(always)]
    fn insert(&mut self, key: T, count: usize) {
        // 空木の場合は追加するノードが根, 根は常に黒ノード
        if self.root == RB_FAST_NIL {
            let root: usize = self.allocate_node(key, RBFastColor::Black, RB_FAST_NIL, count);
            self.root = root;
            self.first = root;
            self.last = root;
            self.unique_count = 1;
            return;
        }

        let mut current: usize = self.root;
        let mut parent: usize = RB_FAST_NIL;
        let mut last_ordering: Ordering = Ordering::Equal;

        // 左右判別して子に追加
        while current != RB_FAST_NIL {
            parent = current;
            let node = self.node(current);
            last_ordering = (self.compare)(&key, node.key());

            match last_ordering {
                Ordering::Less => {
                    current = node.left;
                }
                Ordering::Greater => {
                    current = node.right;
                }
                Ordering::Equal => {
                    self.node_mut(current).node_count += count;
                    self.grow_path(current, count, 0);
                    return;
                }
            }
        }

        // ここに到達したら、同じkeyは存在していない
        // 新規ノードは赤で追加
        let new_node: usize = self.allocate_node(key, RBFastColor::Red, parent, count);

        if last_ordering == Ordering::Less {
            self.node_mut(parent).left = new_node;
        } else {
            self.node_mut(parent).right = new_node;
        }

        self.unique_count += 1;

        // 新しい最小・最大に接する親は、それまでの最小・最大ノード。
        if last_ordering == Ordering::Less && parent == self.first {
            self.first = new_node;
        }
        if last_ordering == Ordering::Greater && parent == self.last {
            self.last = new_node;
        }

        self.grow_path(parent, count, 1);
        self.fix_after_insert(new_node);
    }

    #[inline(always)]
    fn grow_path(&mut self, mut index: usize, count: usize, new_key: usize) {
        while index != RB_FAST_NIL {
            let node = self.node_mut(index);
            node.subtree_size += count;
            node.unique_size += new_key;
            index = node.parent();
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
            if grand_parent == RB_FAST_NIL {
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
                    self.node_mut(parent).set_color(RBFastColor::Black);
                    if uncle != RB_FAST_NIL {
                        self.node_mut(uncle).set_color(RBFastColor::Black);
                    }

                    self.node_mut(grand_parent).set_color(RBFastColor::Red);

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
                    self.node_mut(parent).set_color(RBFastColor::Black);
                    self.node_mut(grand_parent).set_color(RBFastColor::Red);
                    self.rotate_right(grand_parent);
                }
            } else {
                // 親が祖父の右の子である場合
                // 左右を反転した対象ケースを処理
                let uncle: usize = self.node(grand_parent).left;

                // Case 1の対称:
                // 親と祖父がどちらも赤
                if self.is_red(uncle) {
                    self.node_mut(parent).set_color(RBFastColor::Black);

                    if uncle != RB_FAST_NIL {
                        self.node_mut(uncle).set_color(RBFastColor::Black);
                    }

                    self.node_mut(grand_parent).set_color(RBFastColor::Red);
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
                    self.node_mut(parent).set_color(RBFastColor::Black);
                    self.node_mut(grand_parent).set_color(RBFastColor::Red);
                    self.rotate_left(grand_parent);
                }
            }
        }

        // 赤黒木では根は必ず黒
        // 色反転で根が赤になる可能性も → 最後に必ず黒へ戻す
        if self.root != RB_FAST_NIL {
            self.node_mut(self.root).set_color(RBFastColor::Black);
        }
    } // end of method

    /// ノードを削除
    /// zは使用中ノードでなければならない
    /// この関数の最後でzのスロットをFreeにしてkeyをdrop
    #[inline(always)]
    fn remove_node(&mut self, z: usize) {
        // zが first または last だった場合に備えて、削除前に次ノードと前ノードを保存
        // 削除後に z は Free, その後に next_index や prev_index は呼べない
        let next_of_z = if self.first == z { self.next_index(z) } else { RB_FAST_NIL };
        let prev_of_z = if self.last == z { self.prev_index(z) } else { RB_FAST_NIL };

        // 実際に木から取り外されるノードをy
        // z の子が 0 or 1 個なら y == z
        // z の子が2個なら, 後継ノードyをzの位置へ移動
        let mut y: usize = z;

        // yが黒 → 削除によって黒の個数が不足する可能性
        // 削除前の色を保存
        let mut y_original_color: RBFastColor = self.node(y).color();

        // x : yが元いた位置に入ってくる子
        // xがRB_FAST_NILの場合でも, 黒不足がRB_FAST_NIL葉に乗るものとして扱う
        let x: usize;

        // xがRB_FAST_NILの場合, xから親をたどれない
        // xの親を別変数として保存
        let x_parent: usize;

        // XがRB_FAST_NIL → 親の左, 親の右 どちらにいたのか判定できない
        // 削除修正で兄弟判定用に
        let mut x_was_left_child = false;

        // subtree_size, unique_size の更新を開始するノード
        let count_start_node: usize;

        let z_left: usize = self.node(z).left;
        let z_right: usize = self.node(z).right;

        if z_left == RB_FAST_NIL {
            // Case A:
            // zに左部分木がない
            // zを右の子に置き換える
            x = z_right;
            x_parent = self.node(z).parent();
            x_was_left_child = x_parent != RB_FAST_NIL && self.node(x_parent).left == z;

            // zの位置にz_rightを接続
            self.transplant(z, z_right);

            // zの親から上の部分木サイズが変わる
            count_start_node = x_parent;
        } else if z_right == RB_FAST_NIL {
            // Case B:
            // zに右部分木がない
            // zを左の子で置き換える
            x = z_left;
            x_parent = self.node(z).parent();
            x_was_left_child = x_parent != RB_FAST_NIL && self.node(x_parent).left == z;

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

                if x != RB_FAST_NIL {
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
                if z_right != RB_FAST_NIL {
                    self.node_mut(z_right).set_parent(y);
                }
            }

            // zの位置にyを接続
            self.transplant(z, y);

            // zの左部分木をyの左へ接続
            self.node_mut(y).left = z_left;
            if z_left != RB_FAST_NIL {
                self.node_mut(z_left).set_parent(y);
            }

            // yはzの位置を引き継ぐので, 色もzの色を引き継ぐ
            let z_color: RBFastColor = self.node(z).color();
            self.node_mut(y).set_color(z_color);

            // y が直下でない場合、移動後は old_y_parent から y へ到達できる。
            // その経路を下から1回更新すれば、y も正しい子の集計を読める。
            count_start_node = if old_y_parent == z { y } else { old_y_parent };
        }

        // ノード自体が1つ消えるので, ユニークキー数を減らす
        self.unique_count -= 1;

        // 構造変化によるsubtree_size, unique_sizeの変化を反映
        self.update_size_to_root(count_start_node);

        // 黒ノードを実際に取り外した場合, 黒の高さが崩れる可能性
        // xに黒不足が乗っているとみなして, 削除後修正
        if y_original_color == RBFastColor::Black {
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
        if self.root == RB_FAST_NIL {
            self.first = RB_FAST_NIL;
            self.last = RB_FAST_NIL;
            self.unique_count = 0;
        }

        // 最後にzのスロットをFreeに
        // ここでzが持っていたkeyはdrop
        self.free_node(z);
    } // end of method

    /// u の位置を v で置き換える
    /// v が RB_FAST_NIL の場合, u の位置を空にする
    #[inline(always)]
    fn transplant(&mut self, u: usize, v: usize) {
        let parent: usize = self.node(u).parent();

        if parent == RB_FAST_NIL {
            self.root = v;
        } else if self.node(parent).left == u {
            self.node_mut(parent).left = v;
        } else {
            self.node_mut(parent).right = v;
        }

        if v != RB_FAST_NIL {
            self.node_mut(v).set_parent(parent);
        }
    } // end of method

    /// 削除後の赤黒木修正
    /// x が RB_FAST_NILL の場合でも, その仮想null葉の親と左右位置を受け取る
    /// 黒ノードの削除で不足した黒を, 回転と色変更で解消
    #[inline(always)]
    fn fix_after_remove(&mut self, mut x: usize, mut parent: usize, mut x_was_left_child: bool) {
        // xが根に到達する or xが赤になるまで黒を上に押し上げる
        // RB_FAST_NILは黒ノード
        while x != self.root && self.is_black(x) {
            // xがRB_FAST_NILLなら, parentがないと兄弟を決められない
            // parentがRB_FAST_NILなら修正を続けられないので終了
            if parent == RB_FAST_NIL {
                break;
            }

            // xが親の左側?
            // xがRB_FAST_NILLなら, 削除前に保存した x_was_left_child
            let is_left: bool = if x != RB_FAST_NIL { self.node(parent).left == x } else { x_was_left_child };

            if is_left {
                // xが左側になる場合, 兄弟はparentの右の子
                let mut sibling: usize = self.node(parent).right;

                // Case 1:
                // 兄弟が赤
                // 兄弟を黒, 親を赤に左回転すると, 兄弟が黒のケースに変換できる
                if self.is_red(sibling) {
                    self.node_mut(sibling).set_color(RBFastColor::Black);
                    self.node_mut(parent).set_color(RBFastColor::Red);
                    self.rotate_left(parent);

                    // 回転後, xの新しい兄弟を取り直す
                    sibling = self.node(parent).right;
                }

                // 兄弟の左右の子を取得
                // 兄弟がRB_FAST_NILの場合, その子もRB_FAST_NIL
                let sibling_left = if sibling == RB_FAST_NIL { RB_FAST_NIL } else { self.node(sibling).left };
                let sibling_right = if sibling == RB_FAST_NIL { RB_FAST_NIL } else { self.node(sibling).right };

                if self.is_black(sibling_left) && self.is_black(sibling_right) {
                    // Case 2:
                    // 兄弟も兄弟の子も黒
                    // 兄弟を赤にして, 黒不足を parent へ押し上げる
                    if sibling != RB_FAST_NIL {
                        self.node_mut(sibling).set_color(RBFastColor::Red);
                    }

                    x = parent;
                    parent = self.node(parent).parent();
                    x_was_left_child = parent != RB_FAST_NIL && self.node(parent).left == x;
                } else {
                    // Case 3:
                    // 兄弟は黒, 近い子が赤, 遠い子が黒
                    // 兄弟を右回転して Case4: に変換
                    if self.is_black(sibling_right) {
                        if sibling != RB_FAST_NIL {
                            let left: usize = self.node(sibling).left;
                            if left != RB_FAST_NIL {
                                self.node_mut(left).set_color(RBFastColor::Black);
                            }

                            self.node_mut(sibling).set_color(RBFastColor::Red);
                            self.rotate_right(sibling);
                        }
                        sibling = self.node(parent).right;
                    }

                    // Case 4:
                    // 兄弟は黒, 遠い子が赤
                    // 親の色を兄弟へ渡し, 親と遠い子を黒にして左回転
                    if sibling != RB_FAST_NIL {
                        let parent_color: RBFastColor = self.node(parent).color();
                        self.node_mut(sibling).set_color(parent_color);
                    }

                    self.node_mut(parent).set_color(RBFastColor::Black);

                    if sibling != RB_FAST_NIL {
                        let right: usize = self.node(sibling).right;
                        if right != RB_FAST_NIL {
                            self.node_mut(right).set_color(RBFastColor::Black);
                        }
                    }

                    self.rotate_left(parent);

                    // 黒不足は解消, ループを終えるための root を入れる
                    x = self.root;
                    parent = RB_FAST_NIL;
                }
            } else {
                // xが右側にある場合
                // 左右を反転した対称ケースを処理
                let mut sibling = self.node(parent).left;

                // Case 1の対称:
                // 兄弟が赤なら, 兄弟を黒, 親を赤にして右回転
                if self.is_red(sibling) {
                    self.node_mut(sibling).set_color(RBFastColor::Black);
                    self.node_mut(parent).set_color(RBFastColor::Red);
                    self.rotate_right(parent);
                    sibling = self.node(parent).left;
                }

                // 兄弟の左右の子を取得
                let sibling_left: usize = if sibling == RB_FAST_NIL { RB_FAST_NIL } else { self.node(sibling).left };
                let sibling_right: usize = if sibling == RB_FAST_NIL { RB_FAST_NIL } else { self.node(sibling).right };

                if self.is_black(sibling_left) && self.is_black(sibling_right) {
                    // Case 2の対称:
                    // 兄弟と兄弟の子が黒なら, 兄弟を赤にして黒不足を parent へ押し上げる
                    if sibling != RB_FAST_NIL {
                        self.node_mut(sibling).set_color(RBFastColor::Red);
                    }

                    x = parent;
                    parent = self.node(parent).parent();
                    x_was_left_child = parent != RB_FAST_NIL && self.node(parent).left == x;
                } else {
                    // Case 3の対称:
                    // 近い子が赤, 遠い子が黒なら, 兄弟を左回転して Case4 へ変換
                    if self.is_black(sibling_left) {
                        if sibling != RB_FAST_NIL {
                            let right: usize = self.node(sibling).right;
                            if right != RB_FAST_NIL {
                                self.node_mut(right).set_color(RBFastColor::Black);
                            }

                            self.node_mut(sibling).set_color(RBFastColor::Red);
                            self.rotate_left(sibling);
                        }

                        sibling = self.node(parent).left;
                    }

                    // Case 4の対称:
                    // 親の色を兄弟へ渡し, 親と遠い子を黒にして右回転
                    if sibling != RB_FAST_NIL {
                        let parent_color: RBFastColor = self.node(parent).color();
                        self.node_mut(sibling).set_color(parent_color);
                    }

                    self.node_mut(parent).set_color(RBFastColor::Black);

                    if sibling != RB_FAST_NIL {
                        let left: usize = self.node(sibling).left;
                        if left != RB_FAST_NIL {
                            self.node_mut(left).set_color(RBFastColor::Black);
                        }
                    }

                    self.rotate_right(parent);

                    // 黒不足は解消したので, ループを終えるための root を入れる
                    x = self.root;
                    parent = RB_FAST_NIL;
                }
            }
        }

        // xが赤だった場合は, 黒にすることで不足分を吸収
        if x != RB_FAST_NIL {
            self.node_mut(x).set_color(RBFastColor::Black);
        }

        // 根は常に黒
        if self.root != RB_FAST_NIL {
            self.node_mut(self.root).set_color(RBFastColor::Black);
        }
    } // end of method

    /// 指定部分木の最小ノード添字を返す
    /// indexがRB_FAST_NILの場合はRB_FAST_NIL
    #[inline(always)]
    fn first_index(&self, mut index: usize) -> usize {
        if index == RB_FAST_NIL {
            return RB_FAST_NIL;
        }

        while self.node(index).left != RB_FAST_NIL {
            index = self.node(index).left;
        }
        return index;
    } // end of method

    /// 指定部分木の最大ノード添字を返す
    /// indexがRB_FAST_NILの場合はRB_FAST_NIL
    #[inline(always)]
    fn last_index(&self, mut index: usize) -> usize {
        if index == RB_FAST_NIL {
            return RB_FAST_NIL;
        }

        while self.node(index).right != RB_FAST_NIL {
            index = self.node(index).right;
        }
        return index;
    } // end of method

    /// 中間順で次のノード添字を返す
    /// 存在しなければ RB_FAST_NIL
    #[inline(always)]
    fn next_index(&self, index: usize) -> usize {
        let right: usize = self.node(index).right;
        if right != RB_FAST_NIL {
            return self.first_index(right);
        }

        let mut current: usize = index;
        let mut parent: usize = self.node(current).parent();

        while parent != RB_FAST_NIL {
            if self.node(parent).left == current {
                return parent;
            }

            current = parent;
            parent = self.node(current).parent();
        }

        return RB_FAST_NIL;
    } // end of method

    /// 中間順で前のノード添字を返す
    /// 存在しなければ RB_FAST_NIL
    #[inline(always)]
    fn prev_index(&self, index: usize) -> usize {
        let left: usize = self.node(index).left;
        if left != RB_FAST_NIL {
            return self.last_index(left);
        }

        let mut current: usize = index;
        let mut parent: usize = self.node(current).parent();

        while parent != RB_FAST_NIL {
            if self.node(parent).right == current {
                return parent;
            }

            current = parent;
            parent = self.node(current).parent();
        }

        return RB_FAST_NIL;
    } // end of method

    /// lower_boundの添字版
    /// 見つからなければRB_FAST_NIL
    #[inline(always)]
    fn lower_bound_index(&self, key: &T) -> usize {
        let mut current: usize = self.root;
        let mut candidate: usize = RB_FAST_NIL;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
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
    /// 見つからなければRB_FAST_NILL
    #[inline(always)]
    fn upper_bound_index(&self, key: &T) -> usize {
        let mut current: usize = self.root;
        let mut candidate: usize = RB_FAST_NIL;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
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
    /// 見つからなければRB_FAST_NIL
    #[inline(always)]
    fn less_than_max_index(&self, key: &T) -> usize {
        let mut current: usize = self.root;
        let mut candidate = RB_FAST_NIL;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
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
    /// 見つからなければRB_FAST_NIL
    #[inline(always)]
    fn less_than_or_equal_max_index(&self, key: &T) -> usize {
        let mut current: usize = self.root;
        let mut candidate: usize = RB_FAST_NIL;

        while current != RB_FAST_NIL {
            let node: &RBTreeFastNode<T> = self.node(current);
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
} // end of impl RBTreeMultiSetFast<T,F>

impl<T> RBTreeMultiSetFast<T, fn(&T, &T) -> Ordering>
where
    T: Ord,
{
    /// Ordのcmpを使って空の木を作る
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

    /// Ordのcmpを使って,容量を予約した空の木を作る
    #[inline(always)]
    pub fn with_capacity(capacity: usize) -> Self {
        fn compare_ord<T>(left: &T, right: &T) -> Ordering
        where
            T: Ord,
        {
            return left.cmp(right);
        }

        return Self::with_capacity_and_compare(capacity, compare_ord::<T>);
    } // end of method
} // end of impl RBTreeMultiSetFast

impl<T> Default for RBTreeMultiSetFast<T, fn(&T, &T) -> Ordering>
where
    T: Ord,
{
    /// DefaultではOrdのcmp
    #[inline(always)]
    fn default() -> Self {
        return Self::new();
    } // end of method
} // end of impl Default for RBTreeMultiSetFast

#[cfg(test)]
mod red_black_multi_set_fast_invariants {
    use super::{OrdRBTreeMultiSetFast, RB_FAST_NIL, RBFastColor};

    fn check(
        tree: &OrdRBTreeMultiSetFast<i32>,
        index: usize,
        parent: usize,
        low: Option<i32>,
        high: Option<i32>,
        visited: &mut [bool],
    ) -> (usize, usize, usize) {
        if index == RB_FAST_NIL {
            return (0, 0, 1);
        }
        assert!(!std::mem::replace(&mut visited[index], true));
        let node = tree.node(index);
        let key = *node.key();
        assert!(low.is_none_or(|lo| lo < key) && high.is_none_or(|hi| key < hi));
        assert_eq!(node.parent(), parent);
        assert!(node.node_count > 0);
        let red = node.color() == RBFastColor::Red;
        if red {
            assert!(tree.is_black(node.left) && tree.is_black(node.right));
        }
        let (lc, lu, lb) = check(tree, node.left, index, low, Some(key), visited);
        let (rc, ru, rb) = check(tree, node.right, index, Some(key), high, visited);
        assert_eq!(lb, rb);
        assert_eq!(node.subtree_size, lc + node.node_count + rc);
        assert_eq!(node.unique_size, lu + 1 + ru);
        (node.subtree_size, node.unique_size, lb + usize::from(!red))
    }

    #[test]
    fn rotating_and_reusing_slots_preserves_invariants() {
        let mut tree = OrdRBTreeMultiSetFast::new();
        let mut seed = 0xb25a_90cd_u32;
        for step in 0..4000 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let key = (seed % 421) as i32;
            if step < 400 {
                tree.add(step);
            } else if seed & 2 != 0 {
                tree.add_count(key, 3);
            } else if seed & 4 != 0 {
                tree.remove_all(&key);
            } else {
                tree.remove(&key);
            }
            let nil = tree.node(RB_FAST_NIL);
            assert!(nil.key.is_none() && nil.color() == RBFastColor::Black);
            assert_eq!((nil.subtree_size, nil.unique_size), (0, 0));
            assert!(tree.is_black(tree.root));
            let mut seen = vec![false; tree.nodes.len()];
            let (_, unique, _) = check(&tree, tree.root, RB_FAST_NIL, None, None, &mut seen);
            assert_eq!(unique, tree.unique_count());
            assert_eq!(tree.first, tree.first_index(tree.root));
            assert_eq!(tree.last, tree.last_index(tree.root));
            let mut index = tree.free_head;
            let mut free = 0;
            while index != RB_FAST_NIL {
                assert!(!std::mem::replace(&mut seen[index], true));
                assert!(tree.node(index).key.is_none());
                index = tree.node(index).parent();
                free += 1;
            }
            assert_eq!(free, tree.free_slot_count());
            assert!(seen[1..].iter().all(|&x| x));
        }
    }
}
