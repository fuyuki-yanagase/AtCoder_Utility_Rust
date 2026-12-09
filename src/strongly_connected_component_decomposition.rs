// 強連結成分分解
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
//                                    強連結成分分解
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/strongly_connected_component_decomposition.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/strongly_connected_component_decomposition.rs

/// 強連結成分分解（SCC）
///
/// 戻り値:
/// - comp[v] = 頂点 v が属する強連結成分の番号
///
/// 成分番号はトポロジカル順
/// 異なる成分間に u -> v の辺がある場合 comp[u] <= comp[v]
#[inline(always)]
pub fn scc(graph: &[Vec<usize>]) -> Vec<usize> {
    let n = graph.len();

    // 逆向きグラフを作る
    let mut rev = vec![vec![]; n];

    for v in 0..n {
        for &to in &graph[v] {
            rev[to].push(v);
        }
    }

    // 1回目のDFS
    // 帰りがけ順を求める
    let mut used = vec![false; n];
    let mut order = Vec::with_capacity(n);

    for start in 0..n {
        continueif!(used[start]);

        // 再帰を避けるためスタックでDFS (頂点, 次に見る辺の位置)
        let mut stack = vec![(start, 0)];
        used[start] = true;

        while let Some((v, i)) = stack.pop() {
            if i < graph[v].len() {
                // 続きから探索したいので積み直し
                stack.push((v, i + 1));

                let to = graph[v][i];

                if !used[to] {
                    used[to] = true;
                    stack.push((to, 0));
                }
            } else {
                // 全ての子を探索した
                order.push(v);
            }
        }
    }

    // 2回目のDFS
    // 逆グラフをorderの逆順に
    let mut comp = vec![usize::MAX; n];
    let mut group_id = 0;

    for &start in order.iter().rev() {
        continueif!(comp[start] != usize::MAX);

        let mut stack = vec![start];
        comp[start] = group_id;

        while let Some(v) = stack.pop() {
            for &to in &rev[v] {
                if comp[to] == usize::MAX {
                    comp[to] = group_id;
                    stack.push(to);
                }
            }
        }

        group_id += 1;
    }

    return comp;
}
