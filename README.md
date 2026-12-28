# Infinite nested spherical designs with exact point counts at doubling degrees

## Original statement

For every integer $t_0\ge 1$, set $t_j=2^j t_0$ for $j=0,1,\ldots$. Do there exist a constant $\gamma>0$ and a sequence of spherical $t_j$-designs $X_j\subset S^2$ such that at every level $j$ we have $X_j\subsetneq X_{j+1}$, $|X_j|=(t_j+1)^2$ and $\|x-y\|_2\ge \gamma/(t_j+1)$ for all distinct $x,y\in X_j$?

## Source or original work

Yuchen Xiao and Xiaosheng Zhuang ask whether one can double the degree indefinitely while retaining all earlier nodes, the prescribed point counts and uniform separation. They certify a chain of three levels. Zhiqiang Xu and Zili Xu give a large-degree existence result for individual designs. Jian Guo, Chao Li and Lei Wang report the prescribed count for each degree separately.

## Definitions and assumptions

Let $S^2$ be the unit sphere in $\mathbb R^3$ with surface area measure $\mu$ normalized to mass one. A spherical $t$-design is a nonempty finite set $X\subset S^2$ of distinct points satisfying, for every real polynomial $p$ in three coordinates of total degree at most $t$,
$$\frac{1}{|X|}\sum_{x\in X}p(x)=\int_{S^2} p\,d\mu.$$
The distance is the Euclidean chord length. Each step retains the old points in place. The initial degree is prescribed, and the chain and separation constant may depend on it.

[Portal preparation and Lean input](lean/preparation/portal-publication/README.md)

## Original paper

Section 6. Exact point counts for infinite chains with doubling degrees

https://arxiv.org/pdf/2612.15877v1

Paper 6b31a6d8d9872c83a34547fd / 3 / doubling

SHA-256: 2420625fbbc1f010b5c2890db1c3e1c1fffc915e59c1d65634e181f72400c4e3

Section 6, page 22, first open question on the prescribed degree-doubling sequence

For a prescribed degree-doubling sequence tⱼ = 2ʲt₀ on 𝕊², it remains open whether there exists an infinite, uniformly well-separated nested chain with exactly (tⱼ + 1)² points at every level.
