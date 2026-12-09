// 畳み込み（FFT, NTT）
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
//                                 畳み込み（FFT, NTT）
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/convolution.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/convolution.rs

// ======================================================================================
//
// 畳み込み（愚直法）
//
// ======================================================================================

/// 整数列a, bの畳み込みを、定義どおりの二重ループで計算する。
///
/// c[k] = Σ a[i] * b[j]（i + j = kとなるすべての組）
///
/// - 時間計算量: O(NM)、出力用の領域: O(N + M)。
/// - どちらかが空なら空のVecを返す。それ以外の長さはN + M - 1。
/// - 積と加算途中の値を含む、すべての整数演算がi64の範囲内であること。
/// - modは取らない。高速なNTT版を作る際の、小さな入力用の検証基準にも使う。
pub fn convolution_naive_i64(a: &[i64], b: &[i64]) -> Vec<i64> {
    returnif!(a.is_empty() || b.is_empty(), vec![]);

    let mut c = vec![0_i64; a.len() + b.len() - 1];
    for i in 0..a.len() {
        for j in 0..b.len() {
            c[i + j] += a[i] * b[j]
        }
    }
    return c;
} // end of method

// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
//
//                                 畳み込み（FFT）
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/convolution.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/convolution.rs

/// 係数列から、評価点ω^0, ..., ω^(N-1)での値を求める。
/// この順変換では、角度の符号をプラスに統一する。
#[inline(always)]
pub fn fft(a: &mut Vec<Complex64>) -> Vec<Complex64> {
    returnif!(a.is_empty(), vec![]);
    returnif!(a.len() == 1, vec![a[0]]);

    let mut n = 1;
    while n < a.len() {
        n <<= 1;
    }
    a.resize(n, Complex64::new(0.0, 0.0));

    return fft_recursive(a, false);
} // end of fft

/// 逆変換, FFTが返した評価値を受け取る
#[inline(always)]
pub fn ifft(values: &[Complex64]) -> Vec<Complex64> {
    returnif!(values.is_empty(), vec![]);
    assert!(values.len().is_power_of_two(), "評価値の個数は2のべき乗にしてねー(´・ω・｀)");

    let mut a = fft_recursive(values, true);

    // 再帰が終わった後に、変換長Nで1回割る
    let n = values.len() as f64;
    for value in &mut a {
        *value /= n;
    }

    return a;
} // end of ifft

/// 順変換・逆変換共通の再帰
/// 入力長は1以上の2のべき乗
#[inline(always)]
fn fft_recursive(a: &[Complex64], inverse: bool) -> Vec<Complex64> {
    let n = a.len();
    returnif!(n == 1, vec![a[0]]);

    // A(x) = E(x^2) + xO(x^2) に分割
    let mut even: Vec<Complex64> = a.iter().step_by(2).copied().collect();
    let mut odd: Vec<Complex64> = a.iter().skip(1).step_by(2).copied().collect();

    // 子の長さはN/2
    // 子が作る根の角度は親の2倍
    let even_values = fft_recursive(&even, inverse);
    let odd_values = fft_recursive(&odd, inverse);

    // 逆変換では回転方向を反転
    let direction = if inverse { -1.0 } else { 1.0 };
    let omega = Complex64::from_polar(1.0, direction * TAU / n as f64);
    let mut w = Complex64::new(1.0, 0.0);
    let mut values = vec![Complex64::new(0.0, 0.0); n];

    for k in 0..(n / 2) {
        let t = w * odd_values[k];
        values[k] = even_values[k] + t;
        values[k + n / 2] = even_values[k] - t;
        w *= omega;
    }

    return values;
} // end of fft_recursive

/// 実数列の畳み込み, 結果には浮動小数点の丸め誤差を含む
#[inline(always)]
pub fn convolution_fft(a: &[f64], b: &[f64]) -> Vec<f64> {
    returnif!(a.is_empty() || b.is_empty(), vec![]);

    let result_len = a.len() + b.len() - 1;
    let mut n = 1;
    while n < result_len {
        n <<= 1;
    }

    // 積の係数が全部収まる共通の変換長に
    let mut left: Vec<Complex64> = a.iter().map(|&x| Complex64::new(x, 0.0)).collect();
    let mut right: Vec<Complex64> = b.iter().map(|&x| Complex64::new(x, 0.0)).collect();
    left.resize(n, Complex64::new(0.0, 0.0));
    right.resize(n, Complex64::new(0.0, 0.0));

    let mut left_values = fft(&mut left);
    let mut right_values = fft(&mut right);

    // 同じ評価点での値同士をかける
    for k in 0..n {
        left_values[k] *= right_values[k];
    }

    let coefficients = ifft(&left_values);
    return coefficients.iter().take(result_len).map(|z| z.re).collect();
} // end of convolution_fft

// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
//
//                                 畳み込み（NTT）
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/convolution.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/convolution.rs

const NTT_MOD: u64 = 998244353_u64;
const NTT_PRIMITIVE_ROOT: u64 = 3;

/// base^exp mod NTT_MOD を繰り返し二乗法で
#[inline(always)]
fn ntt_pow(mut base: u64, mut exp: u64) -> u64 {
    base %= NTT_MOD;
    let mut result = 1;

    while exp > 0 {
        if (exp & 1) == 1 {
            result = (result * base) % NTT_MOD;
        }
        base = (base * base) % NTT_MOD;
        exp >>= 1;
    }
    return result;
} // end of method

/// 長さnの変換で使う、1の原始n乗根
#[inline(always)]
fn ntt_root(n: usize) -> u64 {
    assert!(
        n.is_power_of_two() && n <= (1_usize << 23),
        "変換長は1以上2^23以下の2のべき乗にしてねー(´・ω・｀)"
    );

    return ntt_pow(NTT_PRIMITIVE_ROOT, (NTT_MOD - 1) / n as u64);
} // end of method

/// 入力はmodを取り、2のべき乗の長さまでゼロパディング
#[inline(always)]
pub fn ntt(a: &mut Vec<u64>) -> Vec<u64> {
    returnif!(a.is_empty(), vec![]);
    assert!(a.len() <= (1_usize << 23), "変換長は2^23以下にしてねー(´・ω・｀)");

    let mut n = 1;
    while n < a.len() {
        n <<= 1;
    }

    for value in a.iter_mut() {
        *value %= NTT_MOD;
    }
    a.resize(n, 0);

    return ntt_recursive(a, false);
}

/// 入力長は1以上の2のべき乗、各要素はNTT_MOD未満。
#[inline(always)]
fn ntt_recursive(a: &[u64], inverse: bool) -> Vec<u64> {
    let n = a.len();
    returnif!(n == 1, vec![a[0]]);

    let even: Vec<u64> = a.iter().step_by(2).copied().collect();
    let odd: Vec<u64> = a.iter().skip(1).step_by(2).copied().collect();

    let even_values = ntt_recursive(&even, inverse);
    let odd_values = ntt_recursive(&odd, inverse);

    let omega = if inverse { ntt_inv(ntt_root(n)) } else { ntt_root(n) };
    let mut w = 1;
    let mut values = vec![0; n];

    for k in 0..(n / 2) {
        let t = (w * odd_values[k]) % NTT_MOD;

        // u64で負にならないように、法を足してから
        values[k] = (even_values[k] + t) % NTT_MOD;
        values[k + n / 2] = (even_values[k] + NTT_MOD - t) % NTT_MOD;

        w = (w * omega) % NTT_MOD;
    }
    return values;
} // end of method

/// mod NTT_MODでの逆元, xは0以外のあまり
#[inline(always)]
fn ntt_inv(x: u64) -> u64 {
    let x = x % NTT_MOD;
    assert_ne!(x, 0, "0には逆元がないよー(´・ω・｀)");
    return ntt_pow(x, NTT_MOD - 2);
} // end of ntt_inv

/// 評価値列から係数列を復元
#[inline(always)]
pub fn intt(values: &[u64]) -> Vec<u64> {
    returnif!(values.is_empty(), vec![]);
    assert!(
        values.len().is_power_of_two() && values.len() <= (1_usize << 23),
        "評価値の個数は1以上2^23以下の2のべき乗にしてねー(´・ω・｀)"
    );

    let normalized: Vec<u64> = values.iter().map(|&x| x % NTT_MOD).collect();
    let mut a = ntt_recursive(&normalized, true);

    // Nで割る代わりにNの逆元をかける
    let inv_n = ntt_inv(values.len() as u64);
    for value in &mut a {
        *value = (*value * inv_n) % NTT_MOD;
    }

    return a;
} // end of method

/// 畳み込みを mod 998244353(NTT_MOD) で
/// 結果の長さは a.len() + b.len() - 1, 片方が空なら空配列
pub fn convolution_ntt(a: &[u64], b: &[u64]) -> Vec<u64> {
    returnif!(a.is_empty() || b.is_empty(), vec![]);

    let result_len = a.len() + b.len() - 1;
    assert!(
        result_len <= (1_usize << 23),
        "畳み込み結果の長さは2^23以下にしてねー(´・ω・｀)"
    );

    let mut n = 1;
    while n < result_len {
        n <<= 1;
    }

    // 同じ評価点で計算するために共通の長さに
    let mut left = a.to_vec();
    let mut right = b.to_vec();
    left.resize(n, 0);
    right.resize(n, 0);

    let mut left_values = ntt(&mut left);
    let mut right_values = ntt(&mut right);

    // C(ω^k) = A(ω^k) * B(ω^k)
    for k in 0..n {
        left_values[k] = (left_values[k] * right_values[k]) % NTT_MOD;
    }

    let mut c = intt(&left_values);
    c.truncate(result_len);
    return c;
} // end of convolution_ntt

// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
//
//                               高速畳み込み（Fast NTT）
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/convolution.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/convolution.rs

// 畳み込み（998244353・反復型radix-4）
// 参考: AtCoder Library convolution.hpp (CC0)
// https://github.com/atcoder/ac-library/blob/master/atcoder/convolution.hpp
//
// 既存のntt/inttとは内部の評価値の順序が異なるため、
// このモジュール内の順変換・逆変換を組み合わせて使用する。
//
// 入力: 任意のu64。結果長は2^23以下。
// 出力: mod 998244353の係数列。片方が空なら空配列。
// 計算量: O(L log L)、領域: O(L)。Lは結果長以上の最小の2のべき乗。
// 片方が16要素以下ならO(n*m)の愚直法へ切り替える。
pub fn convolution_ntt_fast(a: &[u64], b: &[u64]) -> Vec<u64> {
    ntt_fast_impl::convolution(a, b)
}

mod ntt_fast_impl {

    const P: u32 = 998_244_353;
    const MAX_LEN: usize = 1 << 23;

    #[inline(always)]
    fn add(a: u32, b: u32) -> u32 {
        let x = a + b;
        if x >= P { x - P } else { x }
    }

    #[inline(always)]
    fn sub(a: u32, b: u32) -> u32 {
        if a >= b { a - b } else { a + P - b }
    }

    #[inline(always)]
    fn mul(a: u32, b: u32) -> u32 {
        (a as u64 * b as u64 % P as u64) as u32
    }

    fn pow(mut a: u32, mut e: u32) -> u32 {
        let mut r = 1;
        while e > 0 {
            if e & 1 != 0 {
                r = mul(r, a);
            }
            a = mul(a, a);
            e >>= 1;
        }
        r
    }

    struct Info {
        root: [u32; 24],
        iroot: [u32; 24],
        rate2: [u32; 22],
        irate2: [u32; 22],
        rate3: [u32; 21],
        irate3: [u32; 21],
    }

    impl Info {
        fn new() -> Self {
            let mut info = Self {
                root: [0; 24],
                iroot: [0; 24],
                rate2: [0; 22],
                irate2: [0; 22],
                rate3: [0; 21],
                irate3: [0; 21],
            };
            info.root[23] = pow(3, (P - 1) >> 23);
            info.iroot[23] = pow(info.root[23], P - 2);
            for i in (0..23).rev() {
                info.root[i] = mul(info.root[i + 1], info.root[i + 1]);
                info.iroot[i] = mul(info.iroot[i + 1], info.iroot[i + 1]);
            }
            let (mut prod, mut iprod) = (1, 1);
            for i in 0..22 {
                info.rate2[i] = mul(info.root[i + 2], prod);
                info.irate2[i] = mul(info.iroot[i + 2], iprod);
                prod = mul(prod, info.iroot[i + 2]);
                iprod = mul(iprod, info.root[i + 2]);
            }
            let (mut prod, mut iprod) = (1, 1);
            for i in 0..21 {
                info.rate3[i] = mul(info.root[i + 3], prod);
                info.irate3[i] = mul(info.iroot[i + 3], iprod);
                prod = mul(prod, info.iroot[i + 3]);
                iprod = mul(iprod, info.root[i + 3]);
            }
            info
        }
    }

    // ACLと同じ段構成。評価値の並びは通常のNTTと異なるため、
    // 必ずこのforwardとinverseを組み合わせる。
    fn forward(a: &mut [u32], info: &Info) {
        let h = a.len().trailing_zeros() as usize;
        let mut len = 0;
        while len < h {
            if h - len == 1 {
                let p = 1 << (h - len - 1);
                let groups = 1 << len;
                let mut rot = 1;
                for (s, block) in a.chunks_exact_mut(2 * p).enumerate() {
                    let (left, right) = block.split_at_mut(p);
                    for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                        let x = *l;
                        let y = mul(*r, rot);
                        *l = add(x, y);
                        *r = sub(x, y);
                    }
                    if s + 1 < groups {
                        rot = mul(rot, info.rate2[s.trailing_ones() as usize]);
                    }
                }
                len += 1;
            } else {
                let p = 1 << (h - len - 2);
                let groups = 1 << len;
                let mut rot = 1;
                let imag = info.root[2];
                for (s, block) in a.chunks_exact_mut(4 * p).enumerate() {
                    let rot2 = mul(rot, rot);
                    let rot3 = mul(rot2, rot);
                    let (a0, rest) = block.split_at_mut(p);
                    let (a1, rest) = rest.split_at_mut(p);
                    let (a2, a3) = rest.split_at_mut(p);
                    for (((v0, v1), v2), v3) in a0.iter_mut().zip(a1).zip(a2).zip(a3) {
                        let x0 = *v0;
                        let x1 = mul(*v1, rot);
                        let x2 = mul(*v2, rot2);
                        let x3 = mul(*v3, rot3);
                        let t0 = add(x0, x2);
                        let t1 = add(x1, x3);
                        let t2 = sub(x0, x2);
                        let t3 = mul(sub(x1, x3), imag);
                        *v0 = add(t0, t1);
                        *v1 = sub(t0, t1);
                        *v2 = add(t2, t3);
                        *v3 = sub(t2, t3);
                    }
                    if s + 1 < groups {
                        rot = mul(rot, info.rate3[s.trailing_ones() as usize]);
                    }
                }
                len += 2;
            }
        }
    }

    fn inverse(a: &mut [u32], info: &Info) {
        let h = a.len().trailing_zeros() as usize;
        let mut len = h;
        while len > 0 {
            if len == 1 {
                let p = 1 << (h - len);
                let groups = 1 << (len - 1);
                let mut rot = 1;
                for (s, block) in a.chunks_exact_mut(2 * p).enumerate() {
                    let (left, right) = block.split_at_mut(p);
                    for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                        let x = *l;
                        let y = *r;
                        *l = add(x, y);
                        *r = mul(sub(x, y), rot);
                    }
                    if s + 1 < groups {
                        rot = mul(rot, info.irate2[s.trailing_ones() as usize]);
                    }
                }
                len -= 1;
            } else {
                let p = 1 << (h - len);
                let groups = 1 << (len - 2);
                let mut rot = 1;
                let imag = info.iroot[2];
                for (s, block) in a.chunks_exact_mut(4 * p).enumerate() {
                    let rot2 = mul(rot, rot);
                    let rot3 = mul(rot2, rot);
                    let (a0, rest) = block.split_at_mut(p);
                    let (a1, rest) = rest.split_at_mut(p);
                    let (a2, a3) = rest.split_at_mut(p);
                    for (((v0, v1), v2), v3) in a0.iter_mut().zip(a1).zip(a2).zip(a3) {
                        let x0 = *v0;
                        let x1 = *v1;
                        let x2 = *v2;
                        let x3 = *v3;
                        let t0 = add(x0, x1);
                        let t1 = sub(x0, x1);
                        let t2 = add(x2, x3);
                        let t3 = mul(sub(x2, x3), imag);
                        *v0 = add(t0, t2);
                        *v1 = mul(add(t1, t3), rot);
                        *v2 = mul(sub(t0, t2), rot2);
                        *v3 = mul(sub(t1, t3), rot3);
                    }
                    if s + 1 < groups {
                        rot = mul(rot, info.irate3[s.trailing_ones() as usize]);
                    }
                }
                len -= 2;
            }
        }
    }

    /// 入力は任意のu64。出力はmod 998244353の係数列。
    pub(super) fn convolution(a: &[u64], b: &[u64]) -> Vec<u64> {
        if a.is_empty() || b.is_empty() {
            return vec![];
        }
        // 各入力長も先に確認し、結果長の加算を安全な範囲に限定する。
        assert!(a.len() <= MAX_LEN && b.len() <= MAX_LEN, "入力長は2^23以下にしてください");
        let size = a.len() + b.len() - 1;
        assert!(size <= MAX_LEN, "畳み込み結果の長さは2^23以下にしてください");

        // 小さな片方に対しては、変換を行うより愚直法が軽い。
        if a.len().min(b.len()) <= 16 {
            let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
            let short: Vec<u32> = short.iter().map(|&x| (x % P as u64) as u32).collect();
            let mut c = vec![0_u32; size];
            for (i, &x) in long.iter().enumerate() {
                let x = (x % P as u64) as u32;
                for (j, &y) in short.iter().enumerate() {
                    c[i + j] = add(c[i + j], mul(x, y));
                }
            }
            return c.into_iter().map(u64::from).collect();
        }
        let n = size.next_power_of_two();
        let mut left = vec![0_u32; n];
        let mut right = vec![0_u32; n];
        for (out, &x) in left.iter_mut().zip(a) {
            *out = (x % P as u64) as u32;
        }
        for (out, &x) in right.iter_mut().zip(b) {
            *out = (x % P as u64) as u32;
        }

        let info = Info::new();
        forward(&mut left, &info);
        forward(&mut right, &info);
        for (l, &r) in left.iter_mut().zip(&right) {
            *l = mul(*l, r);
        }
        inverse(&mut left, &info);

        // 必要な係数だけ正規化してu64へ戻す。
        let inv_n = pow(n as u32, P - 2);
        left.truncate(size);
        left.into_iter().map(|x| mul(x, inv_n) as u64).collect()
    }
}
