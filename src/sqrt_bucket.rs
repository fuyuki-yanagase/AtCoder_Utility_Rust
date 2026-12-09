// 平方分割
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
//                                       平方分割
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/sqrt_bucket.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/sqrt_bucket.rs

/// 平方分割で処理する単位
///
/// Index(index)
///  - バラ要素1個
///
/// Block(block_id)
///  - 丸ごと処理できるブロック1個
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqrtRangePart {
    /// バラ要素の index
    Index(usize),

    /// 丸ごと処理できる block_id
    Block(usize),
} // end of enum SqrtRangePart

/// 平方分割の区間分解結果
/// 区間 [l, r) を以下の3つに分ける。
///
/// 1. head_indices
///  - 左端のバラ要素
///
/// 2. body_blocks
///  - 丸ごと処理できる中央ブロック
///
/// 3. tail_indices
///  - 右端のバラ要素
///
/// 例えば block_size = 3, 区間 [2, 9) の場合
/// index: 0 1 2 | 3 4 5 | 6 7 8 | 9
/// block:   0   |   1   |   2   | 3
///
/// head_indices = 2..3
/// body_blocks = 1..2
/// tail_indices = 6..9
#[derive(Clone, Debug)]
pub struct SqrtRange {
    /// 左端のバラ要素のindex範囲
    pub head_indexes: Range<usize>,

    /// 中央の丸ごと処理できるblock_id範囲
    pub body_blocks: Range<usize>,

    /// 右端のバラ要素のindex範囲
    pub tail_indexes: Range<usize>,
} // end of struct SqrtRange

impl SqrtRange {
    /// 空区間かを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.head_indexes.is_empty() && self.body_blocks.is_empty() && self.tail_indexes.is_empty();
    } // end of method
} // end of impl Sqrt Range

/// 平方分割の添字管理ライブラリ
///
/// この構造体は「何を集計するか」は持たない。
/// あくまで、配列をブロックに分けるための情報だけを持つ。
/// そのため、以下のような上位構造の土台にできる。
///
/// - 区間和平方分割
/// - 区間最小値平方分割
/// - 遅延加算平方分割
/// - ソート済みブロック平方分割
#[derive(Clone, Debug)]
pub struct SqrtBucket {
    /// 元配列の要素数
    n: usize,

    /// 1ブロックあたりの基本サイズ
    block_size: usize,

    /// ブロックの個数
    block_count: usize,

    /// belong[index] = indexが所属するblock_id
    belong: Vec<usize>,

    /// left[block_id] = block_idの左端index
    left: Vec<usize>,

    /// right[block_id] = block_idの右端index
    /// 半開区間なのでこのrightを含まない
    right: Vec<usize>,
} // end of struct SqrtBucket

impl SqrtBucket {
    /// 要素数nから平方分割を作る
    /// block_sizeは ceil(sqrt(n))
    pub fn new(n: usize) -> Self {
        let block_size = Self::calc_default_block_size(n);
        return Self::with_block_size(n, block_size);
    } // end of constructor

    pub fn with_block_size(n: usize, block_size: usize) -> Self {
        debug_assert!(block_size >= 1, "block size must be least 1");

        // 用意するブロックの個数
        let block_count = if n == 0 { 0 } else { n.div_ceil(block_size) };

        let mut belong = vec![0_usize; n];
        let mut left = vec![0_usize; block_count];
        let mut right = vec![0_usize; block_count];

        for block_id in 0..block_count {
            let l = block_id * block_size;
            let r = std::cmp::min(n, l + block_size);

            left[block_id] = l;
            right[block_id] = r;
            for index in l..r {
                belong[index] = block_id;
            }
        }
        return Self {
            n,
            block_size,
            block_count,
            belong,
            left,
            right,
        };
    } // end of constructor

    /// デフォルトのブロックサイズを計算
    /// cell(sqrt)を整数だけ計算, 実数は使わない
    fn calc_default_block_size(n: usize) -> usize {
        if n <= 1 {
            return 1;
        }

        let mut block_size = 1_usize;
        while block_size <= (n - 1) / block_size {
            block_size += 1;
        }

        return block_size;
    } // end of method

    /// 要素数を返す
    #[inline(always)]
    pub fn len(&self) -> usize {
        return self.n;
    } // end of method

    /// 空かを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.n == 0;
    } // end of method

    /// ブロックサイズを返す
    #[inline(always)]
    pub fn block_size(&self) -> usize {
        return self.block_size;
    } // end of method

    /// ブロック数を返す
    #[inline(always)]
    pub fn block_count(&self) -> usize {
        return self.block_count;
    } // end of method

    /// index が属する block_id を返す
    #[inline(always)]
    pub fn block_id(&self, index: usize) -> usize {
        debug_assert!(index < self.n, "index must be less than n");
        return self.belong[index];
    } // end of method

    /// block_idの左端を返す
    #[inline(always)]
    pub fn block_left(&self, block_id: usize) -> usize {
        debug_assert!(block_id < self.block_count, "block_id must be less than block_count");
        return self.left[block_id];
    } // end of method

    /// block_id の右端 index を返す
    /// 半開区間なので、この index は含まない。
    #[inline(always)]
    pub fn block_right(&self, block_id: usize) -> usize {
        debug_assert!(block_id < self.block_count, "block_id must be less than block_count");
        return self.right[block_id];
    } // end of method

    /// block_id の範囲を返す
    #[inline(always)]
    pub fn block_range(&self, block_id: usize) -> Range<usize> {
        debug_assert!(block_id < self.block_count, "block_id must be less than block_count");

        return self.left[block_id]..self.right[block_id];
    } // end of method

    /// block_id に含まれる要素数を返す
    #[inline(always)]
    pub fn block_len(&self, block_id: usize) -> usize {
        debug_assert!(block_id < self.block_count, "block_id must be less than block_count");

        return self.right[block_id] - self.left[block_id];
    } // end of method

    /// 区間 [l, r) の長さを返す
    #[inline(always)]
    pub fn range_len(&self, l: usize, r: usize) -> usize {
        self.assert_range(l, r);
        return r - l;
    } // end of method

    /// 区間[l, rを平方分割用に分解する
    /// 返り値
    ///  - 左端のバラ要素
    ///  - 中央の丸ごとブロック
    ///  - 右端のバラ要素
    pub fn split_range(&self, l: usize, r: usize) -> SqrtRange {
        self.assert_range(l, r);

        // 空区間の場合は, すべて空として返す
        if l == r {
            return SqrtRange {
                head_indexes: l..l,
                body_blocks: 0..0,
                tail_indexes: r..r,
            };
        }

        // 区間は [l, r) なので、右端の実要素は r - 1
        let left_block: usize = self.belong[l];
        let right_block: usize = self.belong[r - 1];

        // 同じブロック内で完結する場合は, すべてバラ要素として扱う
        if left_block == right_block {
            return SqrtRange {
                head_indexes: l..r,
                body_blocks: 0..0,
                tail_indexes: r..r,
            };
        }

        // 左端ブロックの残りをバラ要素として扱う
        // 中央の完全に含まれるブロックを block_id として扱う
        // 右端ブロックの先頭側をバラ要素として扱う
        return SqrtRange {
            head_indexes: l..self.right[left_block],
            body_blocks: (left_block + 1)..right_block,
            tail_indexes: self.left[right_block]..r,
        };
    } // end of method

    /// 区間 [l, r)に対して平方分割の形で処理する
    ///
    /// バラ要素はeach_indexに渡す
    /// まるごとブロックはeach_blockに渡す
    #[inline(always)]
    pub fn for_each_range<FIndex, FBlock>(&self, l: usize, r: usize, mut each_index: FIndex, mut each_block: FBlock)
    where
        FIndex: FnMut(usize),
        FBlock: FnMut(usize),
    {
        let sqrt_range = self.split_range(l, r);

        for index in sqrt_range.head_indexes {
            each_index(index);
        }
        for block_id in sqrt_range.body_blocks {
            each_block(block_id);
        }
        for index in sqrt_range.tail_indexes {
            each_index(index);
        }
    } // end of method

    /// 区間 [l, r) に対して、処理単位を順番に1つずつ渡す
    /// 2つのクロージャを使わないので VecやSum でも安全に更新可能
    ///
    /// 渡される順番
    ///  1. 左端のバラ要素
    ///  2. 中央のまるごとブロック
    ///  3. 右端のバラ要素
    #[inline(always)]
    pub fn for_each_range_part<F>(&self, l: usize, r: usize, mut f: F)
    where
        F: FnMut(SqrtRangePart),
    {
        let sqrt_range: SqrtRange = self.split_range(l, r);

        // 左端のバラ要素を処理する
        for index in sqrt_range.head_indexes {
            f(SqrtRangePart::Index(index));
        }

        // 中央の丸ごとブロックを処理する
        for block_id in sqrt_range.body_blocks {
            f(SqrtRangePart::Block(block_id));
        }

        // 右端のバラ要素を処理
        for index in sqrt_range.tail_indexes {
            f(SqrtRangePart::Index(index));
        }
    } // end of method

    /// 全ブロックに対して処理する
    #[inline(always)]
    pub fn for_each_block<F>(&self, mut f: F)
    where
        F: FnMut(usize, Range<usize>),
    {
        for block_id in 0..self.block_count {
            f(block_id, self.block_range(block_id));
        }
    } // end of method

    /// 区間 [l, r) が正しいか確認する
    #[inline(always)]
    fn assert_range(&self, l: usize, r: usize) {
        debug_assert!(l <= r, "range must satisfy l <= r");
        debug_assert!(r <= self.n, "range right must be less than or equal to n");
    } // end of method
} // end of impl SqrtBucket

/// 元配列も持つ平方分割用の土台
/// SqrtBucketが添字管理を担当
/// SqrtArray<T>が実際のVec<T>を持つ
///
/// ただし、この構造体は区間和や最小値などの集計値を持たない
/// block_sum, block_min, lazy, sortedなどは上位構造体で持つ
#[derive(Clone, Debug)]
pub struct SqrtArray<T> {
    /// 平方分割の添字管理情報
    bucket: SqrtBucket,

    /// 実際の元配列
    values: Vec<T>,
} // end of struct SqrtArray

impl<T> SqrtArray<T> {
    /// Vec<T>からSqrtArray<T>を作る
    pub fn new(values: Vec<T>) -> Self {
        let n = values.len();
        let bucket = SqrtBucket::new(n);

        return Self {
            bucket,
            values,
        };
    } // end of constructor

    /// block_sizeを指定してSqrtArray<T>を作る
    pub fn with_block_size(values: Vec<T>, block_size: usize) -> Self {
        let n = values.len();
        let bucket = SqrtBucket::with_block_size(n, block_size);

        return Self {
            bucket,
            values,
        };
    } // end of constructor

    /// 要素数を返す
    #[inline(always)]
    pub fn len(&self) -> usize {
        return self.values.len();
    } // end of method

    /// 空かを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.values.is_empty();
    } // end of method

    /// ブロックサイズを返す
    #[inline(always)]
    pub fn block_size(&self) -> usize {
        return self.bucket.block_size();
    } // end of method

    /// ブロック数を返す
    #[inline(always)]
    pub fn block_count(&self) -> usize {
        return self.bucket.block_count();
    } // end of method

    /// index が属する block_id を返す
    #[inline(always)]
    pub fn block_id(&self, index: usize) -> usize {
        return self.bucket.block_id(index);
    } // end of method

    /// block_id の範囲を返す
    #[inline(always)]
    pub fn block_range(&self, block_id: usize) -> Range<usize> {
        return self.bucket.block_range(block_id);
    } // end of method

    /// SqrtBucket を参照する
    /// 上位構造体で細かい添字管理を使いたい場合に使う。
    #[inline(always)]
    pub fn bucket(&self) -> &SqrtBucket {
        return &self.bucket;
    } // end of method

    /// 元配列全体をスライスとして参照する
    #[inline(always)]
    pub fn values(&self) -> &[T] {
        return &self.values;
    } // end of method

    /// 元配列全体を可変スライスとして参照する
    ///
    /// 注意:
    /// -- 上位構造体で block_sum や sorted などを持つ場合、
    /// -- 直接 values_mut で変更すると集計値と不整合になる。
    /// -- その場合は set して rebuild する設計にした方が安全。
    #[inline(always)]
    pub fn values_mut(&mut self) -> &mut [T] {
        return &mut self.values;
    } // end of method

    /// SqrtArray<T> を Vec<T> に戻す
    pub fn into_values(self) -> Vec<T> {
        return self.values;
    } // end of method

    /// 1要素を参照する
    #[inline(always)]
    pub fn get(&self, index: usize) -> &T {
        debug_assert!(index < self.len(), "index must be less than len");
        return &self.values[index];
    } // end of method

    /// 1要素を可変参照する
    ///
    /// 注意:
    /// -- 上位構造体で集計値を持つ場合、この関数を外に出すと不整合の原因になる。
    #[inline(always)]
    pub fn get_mut(&mut self, index: usize) -> &mut T {
        debug_assert!(index < self.len(), "index must be less than len");
        return &mut self.values[index];
    } // end of method

    /// 1要素を書き換える
    ///
    /// SqrtArray<T> 自体は集計値を持たないので、ここでは rebuild は不要。
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: T) {
        debug_assert!(index < self.len(), "index must be less than len");
        self.values[index] = value;
    } // end of method

    /// block_id のスライスを返す
    #[inline(always)]
    pub fn block_slice(&self, block_id: usize) -> &[T] {
        let range = self.bucket.block_range(block_id);
        return &self.values[range];
    } // end of method

    /// block_id の可変スライスを返す
    ///
    /// 注意:
    /// -- 上位構造体で集計値を持つ場合、この関数を外に出すと不整合の原因になる。
    #[inline(always)]
    pub fn block_slice_mut(&mut self, block_id: usize) -> &mut [T] {
        let range = self.bucket.block_range(block_id);
        return &mut self.values[range];
    } // end of method

    /// 区間 [l, r) を平方分割用に分解する
    #[inline(always)]
    pub fn split_range(&self, l: usize, r: usize) -> SqrtRange {
        return self.bucket.split_range(l, r);
    } // end of method

    /// 区間 [l, r) に対して平方分割の形で index/block_id を処理
    #[inline(always)]
    pub fn for_each_range<FIndex, FBlock>(&self, l: usize, r: usize, each_index: FIndex, each_block: FBlock)
    where
        FIndex: FnMut(usize),
        FBlock: FnMut(usize),
    {
        self.bucket.for_each_range(l, r, each_index, each_block);
    } // end of method

    /// 区間 [l, r) に対して平方分割の形で値を参照する
    /// バラ要素は長さ1のスライスとして渡す。
    /// 丸ごとブロックはブロック全体のスライスとして渡す。
    ///
    /// SqrtRangePart を見れば、Index なのか Block なのかを判定できる。
    /// 1つのクロージャだけを使うので、SumやVec を安全に更新できる。
    #[inline(always)]
    pub fn for_each_range_values<F>(&self, l: usize, r: usize, mut f: F)
    where
        F: FnMut(SqrtRangePart, &[T]),
    {
        let sqrt_range: SqrtRange = self.bucket.split_range(l, r);

        // 左端のバラ要素を処理する
        for index in sqrt_range.head_indexes {
            f(SqrtRangePart::Index(index), &self.values[index..(index + 1)]);
        }

        // 中央の丸ごとブロックを処理する
        for block_id in sqrt_range.body_blocks {
            let range = self.bucket.block_range(block_id);
            f(SqrtRangePart::Block(block_id), &self.values[range]);
        }

        // 右端のバラ要素を処理する
        for index in sqrt_range.tail_indexes {
            f(SqrtRangePart::Index(index), &self.values[index..(index + 1)]);
        }
    } // end of method

    /// 全ブロックに対してスライスを渡して処理する
    pub fn for_each_block_values<F>(&self, mut f: F)
    where
        F: FnMut(usize, &[T]),
    {
        for block_id in 0..self.bucket.block_count() {
            f(block_id, self.block_slice(block_id));
        }
    } // end of method
} // end of impl SqrtArray

// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
//
//                                      平方分割 上位構造
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/4f9d7e5464c603cf/src/sqrt_bucket.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/fb6f94b1d523ce47f174b8f69c53a8d0a8698fa5/src/sqrt_bucket.rs

/// 平方分割による区間和
///
/// できること
///  - 1点更新
///  - 1点取得
///  - 区間和取得
///
/// セグ木でできるけど練習用＾
#[derive(Clone, Debug)]
pub struct SqrtRangeSum {
    /// 元配列と平方分割の添字管理
    array: SqrtArray<i64>,

    // block_sum[block_id] = そのブロックの合計値
    block_sum: Vec<i64>,
} // end of struct SqrtRangeSum

impl SqrtRangeSum {
    // Vec<i64> から構築
    pub fn new(values: Vec<i64>) -> Self {
        let array = SqrtArray::new(values);
        return Self::from_array(array);
    } // end of constructor

    /// block_sizeを指定して構築
    pub fn with_block_size(values: Vec<i64>, block_size: usize) -> Self {
        let array = SqrtArray::with_block_size(values, block_size);
        return Self::from_array(array);
    } // end of constructor

    /// SqrtArray<i64>から構築
    fn from_array(array: SqrtArray<i64>) -> Self {
        let block_count = array.block_count();
        let mut this = Self {
            array,
            block_sum: vec![0_i64; block_count],
        };

        for block_id in 0..block_count {
            this.rebuild(block_id);
        }
        return this;
    } // end of constructor

    /// 指定ブロックの合計を作り直す
    fn rebuild(&mut self, block_id: usize) {
        let mut sum = 0_i64;

        for value in self.array.block_slice(block_id) {
            sum += *value;
        }
        self.block_sum[block_id] = sum;
    } // end of method

    /// 要素数を返す
    #[inline(always)]
    pub fn len(&self) -> usize {
        return self.array.len();
    } // end of method

    /// 空かを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.array.is_empty();
    } // end of method

    /// 1要素を取得する
    #[inline(always)]
    pub fn get(&self, index: usize) -> i64 {
        return *self.array.get(index);
    } // end of method

    /// 1要素を書き換える
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: i64) {
        let block_id = self.array.block_id(index);

        self.array.set(index, value);
        self.rebuild(block_id);
    } // end of method

    /// 区間 [l, r) の合計を返す
    #[inline(always)]
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        let sqrt_range = self.array.split_range(l, r);
        let mut answer = 0_i64;

        for index in sqrt_range.head_indexes {
            answer += *self.array.get(index);
        }
        for block_id in sqrt_range.body_blocks {
            answer += self.block_sum[block_id];
        }
        for index in sqrt_range.tail_indexes {
            answer += *self.array.get(index);
        }
        return answer;
    } // end of method
} // end of impl SqrtRangeSum

/// 平方分割による区間最小
///
/// できること
///  - 1点更新
///  - 1点取得
///  - 区間最小値取得
///
/// 空区間のminは定義しにくいので, range_minは l < r を前提に
#[derive(Clone, Debug)]
pub struct SqrtRangeMin {
    /// 元配列と平方分割の添字管理
    array: SqrtArray<i64>,

    /// block_min[block_id] = そのブロックの最小値
    block_min: Vec<i64>,
} // end of struct SqrtRangeMin

impl SqrtRangeMin {
    /// Vec<i64>から構築する
    pub fn new(values: Vec<i64>) -> Self {
        let array = SqrtArray::new(values);
        return Self::from_array(array);
    } // end of constructor

    /// block_sizeを指定して構築
    pub fn with_block_size(values: Vec<i64>, block_size: usize) -> Self {
        let array = SqrtArray::with_block_size(values, block_size);
        return Self::from_array(array);
    } // end of constructor

    /// SqrtArray<i64>から構築する
    fn from_array(array: SqrtArray<i64>) -> Self {
        let block_count = array.block_count();

        let mut this = Self {
            array,
            block_min: vec![i64::MAX; block_count],
        };

        for block_id in 0..block_count {
            this.rebuild(block_id);
        }
        return this;
    } // end of constructor

    /// 指定ブロックの最小値を作り直す
    fn rebuild(&mut self, block_id: usize) {
        let mut minimum = i64::MAX;

        for value in self.array.block_slice(block_id) {
            minimum = std::cmp::min(minimum, *value);
        }
        self.block_min[block_id] = minimum;
    } // end of method

    /// 要素数を返す
    #[inline(always)]
    pub fn len(&self) -> usize {
        return self.array.len();
    } // end of method

    /// 空かを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.array.is_empty();
    } // end of method

    /// 1要素を取得する
    #[inline(always)]
    pub fn get(&self, index: usize) -> i64 {
        return *self.array.get(index);
    } // end of method

    /// 1要素を書き換える
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: i64) {
        let block_id = self.array.block_id(index);

        self.array.set(index, value);
        self.rebuild(block_id);
    } // end of method

    /// 区間 [l, r) の最小値を返す
    /// l == r の空区間は不可
    pub fn range_min(&self, l: usize, r: usize) -> i64 {
        debug_assert!(l < r, "range_min requires non empty range");

        let sqrt_range = self.array.split_range(l, r);
        let mut answer = i64::MAX;

        for index in sqrt_range.head_indexes {
            answer = std::cmp::min(answer, *self.array.get(index));
        }
        for block_id in sqrt_range.body_blocks {
            answer = std::cmp::min(answer, self.block_min[block_id]);
        }
        for index in sqrt_range.tail_indexes {
            answer = std::cmp::min(answer, *self.array.get(index));
        }
        return answer;
    } // end of method
} // end of SqrtRangeMin

/// 遅延加算つき平方分割による区間和
///
/// できること
///  - 区間加算
///  - 1点取得
///  - 1点代入
///  - 区間和取得
///
/// 内部表現
///  - values[index] → lazyを除いた値
///  - lazy[block_id] → ブロック全体に未反映の加算値
///  - block_sum[block_id] → lazyも含んだ実際の合計値
#[derive(Clone, Debug)]
pub struct LazyAddSqrtRangeSum {
    /// 平方分割の添字管理
    bucket: SqrtBucket,

    /// lazyを除いた元配列
    values: Vec<i64>,

    /// ブロックごとの実際の合計値
    block_sum: Vec<i64>,

    /// ブロックごとの遅延加算値
    lazy: Vec<i64>,
} // end of struct LazyAddSqrtRangeSum

impl LazyAddSqrtRangeSum {
    /// Vec<i64> から構築する
    pub fn new(values: Vec<i64>) -> Self {
        let n = values.len();
        let bucket = SqrtBucket::new(n);
        return Self::from_bucket_and_values(bucket, values);
    } // end of constructor

    /// block_sizeを指定して構築
    pub fn with_block_size(values: Vec<i64>, block_size: usize) -> Self {
        let n = values.len();
        let bucket = SqrtBucket::with_block_size(n, block_size);

        return Self::from_bucket_and_values(bucket, values);
    } // end of constructor

    /// SqrtBucketとvaluesから構築する
    fn from_bucket_and_values(bucket: SqrtBucket, values: Vec<i64>) -> Self {
        let block_count = bucket.block_count();

        let mut this = Self {
            bucket,
            values,
            block_sum: vec![0_i64; block_count],
            lazy: vec![0_i64; block_count],
        };

        for block_id in 0..block_count {
            this.rebuild(block_id);
        }
        return this;
    } // end of constructor

    /// 指定ブロックの合計値を作り直す
    /// lazy[block_id]が0の状態で呼ぶ
    #[inline(always)]
    fn rebuild(&mut self, block_id: usize) {
        let mut sum = 0_i64;
        for index in self.bucket.block_range(block_id) {
            sum += self.values[index];
        }
        self.block_sum[block_id] = sum;
    } // end of method

    /// 指定ブロックのlazyをvaluesに反映する
    #[inline(always)]
    fn push(&mut self, block_id: usize) {
        let add_value = self.lazy[block_id];
        if add_value == 0 {
            return;
        }

        for index in self.bucket.block_range(block_id) {
            self.values[index] += add_value;
        }

        self.lazy[block_id] = 0;
        self.rebuild(block_id);
    } // end of method

    /// 要素数を返す
    #[inline(always)]
    pub fn len(&self) -> usize {
        return self.values.len();
    } // end of method

    /// 空かを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.values.is_empty();
    } // end of method

    /// 1要素を取得する
    #[inline(always)]
    pub fn get(&self, index: usize) -> i64 {
        let block_id: usize = self.bucket.block_id(index);
        return self.values[index] + self.lazy[block_id];
    } // end of method

    /// 1要素を実際の値として代入
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: i64) {
        let block_id: usize = self.bucket.block_id(index);

        self.push(block_id);
        self.values[index] = value;
        self.rebuild(block_id);
    } // end of method

    /// 区間 [l, r) にadd_valueを加算
    #[inline(always)]
    pub fn range_add(&mut self, l: usize, r: usize, add_value: i64) {
        let sqrt_range = self.bucket.split_range(l, r);

        if !sqrt_range.head_indexes.is_empty() {
            let block_id: usize = self.bucket.block_id(sqrt_range.head_indexes.start);
            self.push(block_id);

            for index in sqrt_range.head_indexes {
                self.values[index] += add_value;
            }
            self.rebuild(block_id);
        }

        for block_id in sqrt_range.body_blocks {
            let block_len = self.bucket.block_len(block_id) as i64;

            self.lazy[block_id] += add_value;
            self.block_sum[block_id] += add_value * block_len;
        }

        if !sqrt_range.tail_indexes.is_empty() {
            let block_id: usize = self.bucket.block_id(sqrt_range.tail_indexes.start);
            self.push(block_id);

            for index in sqrt_range.tail_indexes {
                self.values[index] += add_value;
            }
            self.rebuild(block_id);
        }
    } // end of method

    /// 区間 [l, r) の合計を返す
    #[inline(always)]
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        let sqrt_range = self.bucket.split_range(l, r);
        let mut answer = 0_i64;

        for index in sqrt_range.head_indexes {
            answer += self.get(index);
        }
        for block_id in sqrt_range.body_blocks {
            answer += self.block_sum[block_id];
        }
        for index in sqrt_range.tail_indexes {
            answer += self.get(index);
        }
        return answer;
    } // end of method
} // end of impl LazyAddSqrtRangeSum

/// 遅延加算 + ソート済みブロック + 累積和付き平方分割
///
/// できるこーと
///  - 区間加算
///  - 1点取得
///  - 1点代入
///  - 区間内で value < x の個数
///  - 区間内で value >= x の個数
///  - 区間内で value < x の合計
///  - 区間内で value >= x の合計
///  - 区間内の max(0, value) の合計
///
/// AtCoder Weekday Contest 104 E問題想定
#[derive(Clone, Debug)]
pub struct LazySortedSqrt {
    /// 平方分割の添字管理
    bucket: SqrtBucket,

    /// Lazyを除いた元配列
    values: Vec<i64>,

    /// ブロックごとの遅延加算値
    lazy: Vec<i64>,

    /// sorted_values[block_id] = ブロック内 values をソートした配列
    sorted_values: Vec<Vec<i64>>,

    /// prefix_sum[block_id][k] = sorted_values[block_id][0..k] の合計
    prefix_sum: Vec<Vec<i64>>,
} // end of struct LazySortedSqrt

impl LazySortedSqrt {
    /// Vec<i64>から構築する
    pub fn new(values: Vec<i64>) -> Self {
        let n = values.len();
        let bucket = SqrtBucket::new(n);

        return Self::from_bucket_and_values(bucket, values);
    } // end of constructor

    /// スライス&[i64]から構築
    pub fn from_slice(values: &[i64]) -> Self {
        return Self::new(values.to_vec());
    } // end of constructor

    /// block_sizeを指定して構築する
    pub fn with_block_size(values: Vec<i64>, block_size: usize) -> Self {
        let n = values.len();
        let bucket = SqrtBucket::with_block_size(n, block_size);

        return Self::from_bucket_and_values(bucket, values);
    } // end of constructor

    /// SqrtBucketとvaluesから構築する
    fn from_bucket_and_values(bucket: SqrtBucket, values: Vec<i64>) -> Self {
        let block_count = bucket.block_count();

        let mut this = Self {
            bucket,
            values,
            lazy: vec![0_i64; block_count],
            sorted_values: vec![Vec::<i64>::new(); block_count],
            prefix_sum: vec![Vec::<i64>::new(); block_count],
        };

        for block_id in 0..block_count {
            this.rebuild(block_id);
        }
        return this;
    } // end of constructor

    /// 指定ブロックのsorted_valuesとprefix_sumを作り直す
    #[inline(always)]
    fn rebuild(&mut self, block_id: usize) {
        let range = self.bucket.block_range(block_id);
        let mut sorted = Vec::<i64>::new();

        for index in range {
            sorted.push(self.values[index]);
        }
        sorted.sort_unstable();

        let mut prefix = vec![0_i64; sorted.len() + 1];
        for i in 0..sorted.len() {
            prefix[i + 1] = prefix[i] + sorted[i];
        }

        self.sorted_values[block_id] = sorted;
        self.prefix_sum[block_id] = prefix;
    } // end of method

    /// 指定ブロックのlazyをvaluesに反映する
    #[inline(always)]
    fn push(&mut self, block_id: usize) {
        let add_value = self.lazy[block_id];
        if add_value == 0 {
            return;
        }

        for index in self.bucket.block_range(block_id) {
            self.values[index] += add_value;
        }
        self.lazy[block_id] = 0;
        self.rebuild(block_id);
    } // end of method

    /// i64のソート済み配列に対するLowerBound
    /// targetはi128に
    ///  → x - lazy が i64の範囲を少し超える場合でも安全に比較可能
    #[inline(always)]
    fn lower_bound_i128(values: &[i64], target: i128) -> usize {
        let mut left = values.len();
        let mut right = 0_usize;

        while right < left {
            let mid = (right + left) / 2;
            if (values[mid] as i128) < target {
                right = mid + 1;
            } else {
                left = mid;
            }
        }
        return left;
    } // end of method

    /// 要素数を返す
    #[inline(always)]
    pub fn len(&self) -> usize {
        return self.values.len();
    } // end of method

    /// 空かを返す
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        return self.values.is_empty();
    } // end of method

    /// 1要素を取得する
    #[inline(always)]
    pub fn get(&self, index: usize) -> i64 {
        let block_id = self.bucket.block_id(index);
        return self.values[index] + self.lazy[block_id];
    } // end of method

    /// 1要素を実際の値として代入
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: i64) {
        let block_id = self.bucket.block_id(index);

        self.push(block_id);
        self.values[index] = value;
        self.rebuild(block_id);
    } // end of method

    /// 区間 [l, r) にadd_valueを加算する
    pub fn range_add(&mut self, l: usize, r: usize, add_value: i64) {
        let sqrt_range = self.bucket.split_range(l, r);

        if !sqrt_range.head_indexes.is_empty() {
            let block_id = self.bucket.block_id(sqrt_range.head_indexes.start);
            self.push(block_id);

            for index in sqrt_range.head_indexes {
                self.values[index] += add_value;
            }
            self.rebuild(block_id);
        }

        for block_id in sqrt_range.body_blocks {
            self.lazy[block_id] += add_value;
        }

        if !sqrt_range.tail_indexes.is_empty() {
            let block_id = self.bucket.block_id(sqrt_range.tail_indexes.start);
            self.push(block_id);

            for index in sqrt_range.tail_indexes {
                self.values[index] += add_value;
            }
            self.rebuild(block_id);
        }
    } // end of method

    /// まるごとブロックについて value < x の値を返す
    #[inline(always)]
    fn block_count_less_than(&self, block_id: usize, x: i64) -> usize {
        let target = (x as i128) - (self.lazy[block_id] as i128);
        return Self::lower_bound_i128(&self.sorted_values[block_id], target);
    } // end of method

    /// まるごとブロックについて values < x の合計を返す
    #[inline(always)]
    fn block_sum_less_than(&self, block_id: usize, x: i64) -> i64 {
        let count = self.block_count_less_than(block_id, x);
        let raw_sum = self.prefix_sum[block_id][count];
        return raw_sum + self.lazy[block_id] * (count as i64);
    } // end of method

    /// まるごとブロックについて value >= x の合計を返す
    #[inline(always)]
    fn block_sum_greater_equal(&self, block_id: usize, x: i64) -> i64 {
        let count_less = self.block_count_less_than(block_id, x);
        let block_len = self.sorted_values[block_id].len();

        let raw_sum = self.prefix_sum[block_id][block_len] - self.prefix_sum[block_id][count_less];
        let count_greater_equal = block_len - count_less;

        return raw_sum + self.lazy[block_id] * (count_greater_equal as i64);
    } // end of method

    /// 区間 [l, r) で value < x の個数を返す
    pub fn count_less_than(&self, l: usize, r: usize, x: i64) -> usize {
        let sqrt_range = self.bucket.split_range(l, r);
        let mut answer = 0_usize;

        for index in sqrt_range.head_indexes {
            if self.get(index) < x {
                answer += 1;
            }
        }

        for block_id in sqrt_range.body_blocks {
            answer += self.block_count_less_than(block_id, x);
        }

        for index in sqrt_range.tail_indexes {
            if self.get(index) < x {
                answer += 1;
            }
        }
        return answer;
    } // end of method

    /// 区間 [l, r) でvalue >= xの個数を返す
    ///  value >= x の個数は, 区間長 - value < x の個数で求める
    #[inline(always)]
    pub fn count_greater_equal(&self, l: usize, r: usize, x: i64) -> usize {
        let range_len = r - l;
        let count_less = self.count_less_than(l, r, x);
        return range_len - count_less;
    } // end of method

    /// 区間 [l, r) でvalue < x の合計を返す
    #[inline(always)]
    pub fn sum_less_than(&self, l: usize, r: usize, x: i64) -> i64 {
        let sqrt_range = self.bucket.split_range(l, r);
        let mut answer = 0_i64;

        for index in sqrt_range.head_indexes {
            let value = self.get(index);
            if value < x {
                answer += value;
            }
        }

        for block_id in sqrt_range.body_blocks {
            answer += self.block_sum_less_than(block_id, x);
        }

        for index in sqrt_range.tail_indexes {
            let value = self.get(index);
            if value < x {
                answer += value;
            }
        }
        return answer;
    } // end of method

    /// 区間 [l, r) で value >= xの合計を返す
    pub fn sum_greater_equal(&self, l: usize, r: usize, x: i64) -> i64 {
        let sqrt_range = self.bucket.split_range(l, r);
        let mut answer = 0_i64;

        for index in sqrt_range.head_indexes {
            let value = self.get(index);
            if value >= x {
                answer += value;
            }
        }

        for block_id in sqrt_range.body_blocks {
            answer += self.block_sum_greater_equal(block_id, x);
        }

        for index in sqrt_range.tail_indexes {
            let value = self.get(index);
            if value >= x {
                answer += value;
            }
        }
        return answer;
    } // end of method

    /// 区間 [l, r) の max(0, value) の合計を返す
    /// value == 0 は足しても変わらないので, value >= 0 の合計として計算
    pub fn sum_max_zero(&self, l: usize, r: usize) -> i64 {
        return self.sum_greater_equal(l, r, 0);
    } // end of method
} // end of impl LazySortedSqrt 
