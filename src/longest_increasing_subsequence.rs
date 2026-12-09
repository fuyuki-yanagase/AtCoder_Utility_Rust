// 最長増加部分列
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
//                                    最長増加部分列
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/longest_increasing_subsequence.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/longest_increasing_subsequence.rs

// ======================================================================================
//
// 最大連続増加部分列
//
// ======================================================================================

/// 広義単調増加する最大連続区間を [l, r) で返す。
#[rustfmt::skip]
#[inline(always)]
pub fn non_decreasing_ranges<T: Ord>(a: &[T]) -> Vec<(usize, usize)> {
    let n = a.len();
    if n == 0 { return Vec::new(); }

    let mut res = Vec::new();
    let mut l = 0;
    for i in 1..n {
        if a[i - 1] > a[i] {
            res.push((l, i));
            l = i;
        }
    }

    res.push((l, n));
    return res;
}

/// 狭義単調増加する最大連続区間を [l, r) で返す。
#[rustfmt::skip]
#[inline(always)]
pub fn increasing_ranges<T: Ord>(a: &[T]) -> Vec<(usize, usize)> {
    let n = a.len();
    if n == 0 { return Vec::new(); }

    let mut res = Vec::new();
    let mut l = 0;

    for i in 1..n {
        if a[i - 1] >= a[i] {
            res.push((l, i));
            l = i;
        }
    }

    res.push((l, n));
    return res;
}

/// 隣接する2要素が `f(prev, next)` を満たし続ける最大区間を返す。
#[rustfmt::skip]
#[inline(always)]
pub fn monotonic_ranges<T, F>(a: &[T], mut f: F) -> Vec<(usize, usize)>
where F: FnMut(&T, &T) -> bool
{
    if a.is_empty() { return Vec::new(); }
    let mut res = Vec::new();
    let mut l = 0;

    for i in 1..a.len() {
        if !f(&a[i - 1], &a[i]) {
            res.push((l, i));
            l = i;
        }
    }

    res.push((l, a.len()));
    return res;
}

// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
//
//                                  最長増加部分列 (LIS, 非連続)
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/longest_increasing_subsequence.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/longest_increasing_subsequence.rs

/// LISの本体 O(N logN)
/// strict: true→狭義単調増加 false→広義単調増加
/// return: (index, dp)
///     → index: 最長部分列を構成するインデックス(昇順)
///     → dp[i]: a[i]を末尾とする最長部分列の長さ
#[rustfmt::skip]
pub fn lis_core<T: Ord>(a: &[T], strict: bool) -> (Vec<usize>, Vec<usize>) {
    const NONE: usize = usize::MAX;
    let n = a.len();

    // tail[k]=長さk+1の部分列の末尾として最小の値を持つ要素のインデックス
    let mut tail: Vec<usize> = Vec::new();
    let mut prev = vec![NONE; n];
    let mut dp = vec![0; n];

    for i in 0..n {
        let pos = if strict { 
            tail.partition_point(|&j| a[j] < a[i]) 
        } else { 
            tail.partition_point(|&j| a[j] <= a[i]) 
        };
        
        dp[i] = pos + 1;
        if pos > 0 { prev[i] = tail[pos - 1]; }
        if pos == tail.len() { tail.push(i); } else { tail[pos] = i; }
    }

    // 復元
    let mut index = Vec::with_capacity(tail.len());
    let mut current = tail.last().copied().unwrap_or(NONE);
    while current != NONE {
        index.push(current);
        current = prev[current];
    }
    index.reverse();
    return (index, dp);
}

/// 狭義単調増加する最長部分列のインデックスを返す
#[inline(always)]
pub fn increasing_subsequence<T: Ord>(a: &[T]) -> Vec<usize> {
    lis_core(a, true).0
}

/// 広義単調増加する最長部分列のインデックスを返す
#[inline(always)]
pub fn non_decreasing_subsequence<T: Ord>(a: &[T]) -> Vec<usize> {
    lis_core(a, false).0
}

/// dp[i] = a[i] で終わる狭義単調増加部分列の最大長
#[inline(always)]
pub fn increasing_subsequence_dp<T: Ord>(a: &[T]) -> Vec<usize> {
    lis_core(a, true).1
}

/// dp[i] = a[i] で終わる広義単調増加部分列の最大長
#[inline(always)]
pub fn non_decreasing_subsequence_dp<T: Ord>(a: &[T]) -> Vec<usize> {
    lis_core(a, false).1
}

/// `f(prev, next)` を満たし続ける最長部分列のインデックスを返す。O(N^2)
///
/// f は任意の条件でよい（例: `|x, y| y - x <= 3`）。
/// 単純な大小比較なら O(N log N) の関数を使うこと。
#[rustfmt::skip]
pub fn monotonic_subsequence<T, F>(a: &[T], mut f: F) -> Vec<usize>
where
    F: FnMut(&T, &T) -> bool,
{
    const NONE: usize = usize::MAX;
    let n = a.len();
    if n == 0 { return Vec::new(); }

    let mut dp = vec![1_usize; n];
    let mut prev = vec![NONE; n];

    for i in 0..n {
        for j in 0..i {
            if dp[j] + 1 > dp[i] && f(&a[j], &a[i]) {
                dp[i] = dp[j] + 1;
                prev[i] = j;
            }
        }
    }

    let mut current = (0..n).max_by_key(|&i| dp[i]).unwrap();
    let mut index = Vec::new();
    while current != NONE {
        index.push(current);
        current = prev[current];
    }
    index.reverse();
    return index;
}
