// 最大流量(Dinic)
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
//                                      最大流量(Dinic)
//
// ======================================================================================
// ======================================================================================
// ======================================================================================
// ======================================================================================
// Library URL : https://fuyuki-connect.net/libraries/rust/9a4fd5b0ec3e19b5/src/maximum_flow.rs
// Library URL : https://github.com/fuyuki-yanagase/AtCoder_Utility_Rust/blob/621a88eeea77c8d8aaccdb3bafe1e99b3dec5d1c/src/maximum_flow.rs

/// 残余グラフ上の辺。元の有向辺とその逆辺を同じ型で持つ。
struct MFEdge {
    to: usize,
    capacity: i64,
    rev: usize, // graph[to] にある逆辺の添字
}

/// Dinic法による有向グラフの最大流量問題
/// 頂点番号は0-indexed, 容量と流量はi64
/// 一般のグラフで O(V^2 E)
/// 二部グラフで O(E √V)
pub struct MaximumFlowDinic {
    graph: Vec<Vec<MFEdge>>,
    level: Vec<usize>,
    iter: Vec<usize>,
}

impl MaximumFlowDinic {
    /// 頂点数nの空グラフを構築
    pub fn new(n: usize) -> Self {
        return Self {
            graph: (0..n).map(|_| Vec::<MFEdge>::new()).collect(),
            level: vec![UINF; n],
            iter: vec![0; n],
        };
    }

    // 容量capacity の有効辺 from → to を追加
    // 平行辺と自己ループも可
    #[inline]
    pub fn add_edge(&mut self, from: usize, to: usize, capacity: i64) {
        assert!(capacity >= 0, "辺の容量は0以上にしてねー(´・ω・｀)");
        let from_index = self.graph[from].len();
        let mut to_index = self.graph[to].len();

        // 自己ループでは同じリストに正辺を追加した次の位置が逆辺
        if from == to {
            to_index += 1;
        }

        self.graph[from].push(MFEdge {
            to,
            capacity,
            rev: to_index,
        });
        self.graph[to].push(MFEdge {
            to: from,
            capacity: 0,
            rev: from_index,
        });
    }

    // 残余容量が正の辺を使い、sから各頂点までの最短距離を求める
    #[inline]
    fn bfs(&mut self, s: usize, t: usize) -> bool {
        self.level.fill(UINF);
        self.level[s] = 0;

        let mut queue = VecDeque::<usize>::new();
        queue.push_back(s);

        while let Some(v) = queue.pop_front() {
            for edge in &self.graph[v] {
                if edge.capacity > 0 && self.level[edge.to] == UINF {
                    self.level[edge.to] = self.level[v] + 1;
                    queue.push_back(edge.to);
                }
            }
        }

        return self.level[t] != UINF;
    }

    /// 現在のレベルグラフで増加道を1本探し、実際に流した量を返す
    fn dfs(&mut self, s: usize, t: usize, path: &mut Vec<(usize, i64)>) -> i64 {
        path.clear();
        let mut v = s;
        let mut bottleneck = LINF;

        while v != t {
            let i = self.iter[v];
            let Some(edge) = self.graph[v].get(i) else {
                // vから終点に進めない。親に戻ってその次の辺から再開
                let Some((parent, parent_bottleneck)) = path.pop() else {
                    return 0;
                };
                v = parent;
                bottleneck = parent_bottleneck;
                self.iter[v] += 1;
                continue;
            };

            if edge.capacity > 0 && self.level[edge.to] == self.level[v] + 1 {
                // 戻ったときのために、この辺を通る前の最小残余容量を覚えておく
                // 成功した辺に容量が残る場合に備え, iter[v]はここでは進めない
                path.push((v, bottleneck));
                bottleneck = bottleneck.min(edge.capacity);
                v = edge.to;
            } else {
                self.iter[v] += 1;
            }
        }

        for &(from, _) in path.iter() {
            // 探索中の iter[from] はその頂点から実際に進んだ辺
            let edge = &mut self.graph[from][self.iter[from]];
            edge.capacity -= bottleneck;
            let (to, rev) = (edge.to, edge.rev);
            // 後の増加道でこの流量を取り消せるように対応する逆辺にも反映
            self.graph[to][rev].capacity += bottleneck;
        }
        return bottleneck;
    }

    /// 現在の残余グラフでsからtに流せるだけ流す
    pub fn maxflow(&mut self, s: usize, t: usize) -> i64 {
        assert!(s < self.graph.len() && t < self.graph.len(), "頂点番号が範囲外です");
        returnif!(s == t, 0);

        let mut flow = 0_i64;
        let mut path = Vec::<(usize, i64)>::new();
        while self.bfs(s, t) {
            // レベルを作り直すたびに各頂点で調べる
            self.iter.fill(0);
            loop {
                let f = self.dfs(s, t, &mut path);
                breakif!(f == 0);
                flow += f;
            }
        }
        return flow;
    }
}

#[cfg(test)]
mod tests {
    use super::MaximumFlowDinic;

    fn shared_edge_graph() -> MaximumFlowDinic {
        let mut mf = MaximumFlowDinic::new(5);
        for (from, to, cap) in [(0, 1, 2), (1, 2, 1), (1, 3, 1), (2, 4, 1), (3, 4, 1)] {
            mf.add_edge(from, to, cap);
        }
        mf
    }

    #[test]
    fn shared_edge_maxflow() {
        let mut mf = shared_edge_graph();
        assert_eq!(mf.maxflow(0, 4), 2);
        assert_eq!(mf.maxflow(0, 4), 0);
    }

    #[test]
    fn shared_edge_in_same_level_graph() {
        let mut mf = shared_edge_graph();
        let mut path = Vec::new();
        assert!(mf.bfs(0, 4));

        // 0 → 1 を使う増加道を、同じ BFS の直後に 2 本見つける。
        assert_eq!(mf.dfs(0, 4, &mut path), 1);
        assert_eq!(mf.dfs(0, 4, &mut path), 1);
        assert_eq!(mf.dfs(0, 4, &mut path), 0);
    }

    #[test]
    fn reroutes_with_reverse_edge() {
        let mut mf = MaximumFlowDinic::new(6);
        for (from, to) in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 3), (3, 5), (4, 5)] {
            mf.add_edge(from, to, 1);
        }

        // 0 → 1 → 3 → 5 を選んだ後、3 → 1 の逆辺で流量を振り替える。
        assert_eq!(mf.maxflow(0, 5), 2);
    }

    #[test]
    fn parallel_edges() {
        let mut mf = MaximumFlowDinic::new(3);
        mf.add_edge(0, 1, 2);
        mf.add_edge(0, 1, 3);
        mf.add_edge(1, 2, 10);
        assert_eq!(mf.maxflow(0, 2), 5);
    }

    #[test]
    fn unreachable_sink() {
        let mut mf = MaximumFlowDinic::new(3);
        mf.add_edge(0, 1, 5);
        assert_eq!(mf.maxflow(0, 2), 0);
    }

    #[test]
    fn self_loop_reverse_indices() {
        let mut mf = MaximumFlowDinic::new(2);
        mf.add_edge(0, 0, 10);
        mf.add_edge(0, 1, 3);
        assert_eq!(mf.graph[0][0].rev, 1);
        assert_eq!(mf.graph[0][1].rev, 0);
        assert_eq!(mf.maxflow(0, 0), 0);
        assert_eq!(mf.maxflow(0, 1), 3);
    }
}
