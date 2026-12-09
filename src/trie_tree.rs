// Trie木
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
//                                        Trie木
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/trie_tree.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/trie_tree.rs

#[derive(Debug)]
pub struct ByteTrieNode {
    /// 次のbyteから子ノード番号への対応
    /// 1byte文字全部に対応
    children: HashMap<u8, usize>,

    /// このノードを通る単語数
    /// 同じ単語を複数回insertしたら重複して数える
    pass_count: usize,

    /// このノードで終わる単語数
    /// 同じ単語を複数回insertしたら重複して数える
    end_count: usize,
} // end of struct ByteTrieNode

impl ByteTrieNode {
    #[inline(always)]
    pub fn new() -> Self {
        return Self {
            children: HashMap::new(),
            pass_count: 0,
            end_count: 0,
        };
    } // end of constructor
} // end of impl ByteTrieNode

#[derive(Debug)]
pub struct ByteTrie {
    /// ノードをVecでまとめて管理
    /// rootは常にnodes[0]
    nodes: Vec<ByteTrieNode>,

    /// 登録されている単語数
    /// 重複も別々に数える
    len: usize,
} // end of struct ByteTrie

impl ByteTrie {
    pub fn new() -> Self {
        return Self {
            nodes: vec![ByteTrieNode::new()],
            len: 0,
        };
    } // end of constructor

    /// &strをbyte列として追加
    /// ASCII文字を想定
    #[inline(always)]
    pub fn insert(&mut self, word: &str) {
        self.insert_bytes(word.as_bytes());
    } // end of method

    /// &[u8]をそのまま追加
    /// 任意の1byte文字
    #[inline(always)]
    pub fn insert_bytes(&mut self, word: &[u8]) {
        // rootから開始, 全体の文字列数とrootを通る文字列数をカウント
        let mut current_index: usize = 0;
        self.len += 1;
        self.nodes[current_index].pass_count += 1;

        for &byte in word.iter() {
            // すでに辺があるなら子ノードへ進む
            let next_index = if let Some(&child_index) = self.nodes[current_index].children.get(&byte) {
                child_index
            }
            // 辺がないなら新しくノードを作る
            else {
                let child_index = self.nodes.len();
                self.nodes.push(ByteTrieNode::new());
                self.nodes[current_index].children.insert(byte, child_index);
                child_index
            };

            // このノードを通る文字列数をカウント
            current_index = next_index;
            self.nodes[current_index].pass_count += 1;
        }

        self.nodes[current_index].end_count += 1;
    } // end of method

    /// &strと完全一致する文字列が存在するか
    #[inline(always)]
    pub fn contains(&self, word: &str) -> bool {
        return self.count_word(word) > 0;
    } // end of method

    /// &[u8]と完全一致する文字列が存在するか
    #[inline(always)]
    pub fn contains_bytes(&self, word: &[u8]) -> bool {
        return self.count_word_bytes(word) > 0;
    } // end of method

    /// &strと完全一致する文字列数を返す
    #[inline(always)]
    pub fn count_word(&self, word: &str) -> usize {
        return self.count_word_bytes(word.as_bytes());
    } // end of method

    /// &[u8]と完全一致する文字列数を返す
    #[inline(always)]
    pub fn count_word_bytes(&self, word: &[u8]) -> usize {
        // 文字列の終端ノードを探す
        match self.get_node_index(word) {
            Some(index) => {
                return self.nodes[index].end_count;
            }
            None => {
                return 0;
            }
        }
    } // end of method

    /// prefixから始まる文字列が存在するか
    #[inline(always)]
    pub fn starts_with(&self, prefix: &str) -> bool {
        return self.count_prefix(prefix) > 0;
    } // end of method

    /// prefixから始まるバイト列が存在するか
    #[inline(always)]
    pub fn starts_with_bytes(&self, prefix: &[u8]) -> bool {
        return self.count_prefix_bytes(prefix) > 0;
    } // end of method

    /// prefixから始まる文字列数
    #[inline(always)]
    pub fn count_prefix(&self, prefix: &str) -> usize {
        return self.count_prefix_bytes(prefix.as_bytes());
    } // end of method

    /// byte prefixから始まる文字列数
    #[inline(always)]
    pub fn count_prefix_bytes(&self, prefix: &[u8]) -> usize {
        // prefixの終端ノードを返す
        match self.get_node_index(prefix) {
            Some(index) => {
                return self.nodes[index].pass_count;
            }
            None => {
                return 0;
            }
        }
    } // end of method

    /// &strを1個削除
    #[inline(always)]
    pub fn remove(&mut self, word: &str) -> bool {
        return self.remove_bytes(word.as_bytes());
    } // end of method

    /// &[u8]を1個削除
    #[inline(always)]
    pub fn remove_bytes(&mut self, word: &[u8]) -> bool {
        let mut current_index: usize = 0;

        // 削除後に不要な辺を消すために通った経路を保存
        // current_indexからbyteでchild_indexへ移動
        let mut path: Vec<(usize, u8, usize)> = Vec::with_capacity(word.len());

        // byteを1つずつたどる
        for &byte in word.iter() {
            // 次の辺が存在しないならこの単語は登録されていない
            let Some(&child_index) = self.nodes[current_index].children.get(&byte) else {
                return false;
            };

            path.push((current_index, byte, child_index));
            current_index = child_index;
        }

        // 終端ノードに到達しても, そこで終わる単語がないなら完全一致ではない
        // abcが登録されていて, abを削除しようとした
        if self.nodes[current_index].end_count == 0 {
            return false;
        }

        // 全体の単語, rootのカウントを減らす
        self.len -= 1;
        debug_assert!(self.nodes[0].pass_count > 0);
        self.nodes[0].pass_count -= 1;

        // 通ったノードのカウントを減らす
        for &(_, _, child_index) in path.iter() {
            debug_assert!(self.nodes[child_index].pass_count > 0);
            self.nodes[child_index].pass_count -= 1;
        }

        // 終端ノードで終わる単語数を1つ減らす
        debug_assert!(self.nodes[current_index].end_count > 0);
        self.nodes[current_index].end_count -= 1;

        // 後ろから見て, もう使用されていないノードへの辺を削除
        for &(parent_index, byte, child_index) in path.iter().rev() {
            if self.nodes[child_index].pass_count == 0 {
                self.nodes[parent_index].children.remove(&byte);
            } else {
                break;
            }
        }
        return true;
    } // end of method

    /// 登録されている文字列数
    #[inline(always)]
    pub fn len(&self) -> usize {
        return self.len;
    } // end of method

    /// 空？
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.len == 0;
    } // end of method

    /// wordの終端ノード番号を返す
    #[inline(always)]
    fn get_node_index(&self, word: &[u8]) -> Option<usize> {
        let mut current_index = 0;

        // byteを1つずつたどる
        for &byte in word.iter() {
            match self.nodes[current_index].children.get(&byte) {
                Some(&child_index) => {
                    current_index = child_index;
                }
                None => {
                    return None;
                }
            }
        }

        return Some(current_index);
    } // end of method

    /// 他の単語との最長共通プレフィックスを求める
    #[inline(always)]
    pub fn max_lcp_with_other(&self, word: &[u8]) -> usize {
        let mut current_index: usize = 0;
        let mut depth: usize = 0;

        // 最大LCP長
        let mut answer: usize = 0;

        for &byte in word.iter() {
            // このbyteの辺がなければ終了
            let Some(&next_index) = self.nodes[current_index].children.get(&byte) else {
                break;
            };

            // 1文字先に
            depth += 1;
            current_index = next_index;

            // pass_countが2以上なら, 自分以外にもこのprefixを持つ文字列があるはず
            if self.nodes[current_index].pass_count >= 2 {
                answer = depth;
            }
        }

        return answer;
    } // end of method
} // end of impl ByteTrie

impl Default for ByteTrieNode {
    #[inline(always)]
    fn default() -> Self {
        return Self::new();
    } // end of constructor
} // end of impl Default for ByteTrieNode

impl Default for ByteTrie {
    #[inline(always)]
    fn default() -> Self {
        return Self::new();
    } // end of constructor
} // end of impl Default for ByteTrie
