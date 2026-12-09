// 二分探索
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
//                                       二分探索
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/9a4fd5b0ec3e19b5/src/lower_bound.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/621a88eeea77c8d8aaccdb3bafe1e99b3dec5d1c/src/lower_bound.rs

/// ソート済み配列でx以上の要素の位置を返す
/// 存在しない場合は None
#[inline(always)]
pub fn lower_bound<T: Ord>(arr: &[T], x: &T) -> Option<usize> {
    let mut left = 0_usize;
    let mut right = arr.len();

    while left < right {
        let mid = left + (right - left) / 2;
        if arr[mid] < *x {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    return if left < arr.len() { Some(left) } else { None };
} // end of method

/// ソート済み配列でxより大きい要素の位置を返す
/// 存在しない場合は None
#[inline(always)]
pub fn upper_bound<T: Ord>(arr: &[T], x: &T) -> Option<usize> {
    let mut left = 0_usize;
    let mut right = arr.len();

    while left < right {
        let mid = left + (right - left) / 2;
        if arr[mid] <= *x {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    return if left < arr.len() { Some(left) } else { None };
} // end of method

/// ソート済み配列でx未満の最大値のindexを返す
/// 存在しない場合はNone
#[inline(always)]
pub fn less_than_max<T: Ord>(arr: &[T], x: &T) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }

    // x以上の位置を出して, ここからずらす
    let index = lower_bound(arr, x);

    if let Some(i) = index {
        // これより小さい値は無い
        if i == 0 {
            return None;
        }

        // iの1つ左がLess Than Max
        return Some(i - 1);
    }

    // lower_boundがNoneの場合, 最後の要素がLess Than Max
    return Some(arr.len() - 1);
} // end of method

/// ソート済み配列でx以下の最大値のindexを返す
/// 存在しない場合はNone
pub fn less_than_or_equal_max<T: Ord>(arr: &[T], x: &T) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }

    // x超過の位置を出して、ここからずらす
    let index = upper_bound(arr, x);

    if let Some(i) = index {
        // これ以下の値は無い
        if i == 0 {
            return None;
        }

        // iの1つ左が欲しいやつ
        return Some(i - 1);
    }

    // upper_boundがNoneの場合, 最後の要素が欲しいやつ
    return Some(arr.len() - 1);
} // end of method
