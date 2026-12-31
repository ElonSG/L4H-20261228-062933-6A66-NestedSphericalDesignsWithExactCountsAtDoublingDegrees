# Keeping the prescribed 25 points in an 81-point spherical design

The exact 25-point configuration in the opening of [topic issue #2](https://github.com/lean4human/L4H-20261228-062933-6A66-NestedSphericalDesignsWithExactCountsAtDoublingDegrees/issues/2) is contained in an exact spherical 8-design with exactly 81 distinct points. Together with its prescribed four- and nine-point subsets, this gives a four-level nested prefix at degrees 1, 2, 4 and 8. The same normalized chord separation $\gamma=7/5$ works at all four levels. The argument is finite and leaves the infinite-chain question open. [Xiao and Zhuang, §6](https://arxiv.org/pdf/2612.15877v1#page=22)

Xiao and Zhuang’s Proposition 5.2 certifies a different nine-, 25- and 81-point chain. That result and the single-design existence theorem of Guo, Li and Wang do not specify an 81-point set that retains these 25 points. The earlier Gram test for the prescribed configuration gives positive residual moments on squares. The construction below gives the additional distinct equal-weight points. [Xiao and Zhuang, Proposition 5.2](https://arxiv.org/pdf/2612.15877v1#page=18) · [Guo, Li and Wang, Theorem 1.1](https://arxiv.org/pdf/2612.37120v1) · [Prior Gram test](https://github.com/lean4human/L4H-20261228-062933-6A66-NestedSphericalDesignsWithExactCountsAtDoublingDegrees/issues/2#issuecomment-8195539206)

## The prescribed points

Write $w=x+iy$ for the horizontal coordinate. The old three rings have heights $0,1/\sqrt2,-1/\sqrt2$ and unit direction cubes $1,i,-i$. The four-point subset uses the old upper points at angles $30^\circ,150^\circ$ and their antipodes. The remaining configuration consists of the north pole and five rings at the five roots of
$$
P(z)=z^5+z^4/3-2z^3/3-10z^2/81+97z/1944+1/200.
$$
The verifier brackets each root in a subinterval of the bracket in issue #2, using strict opposite signs of $P$ at its endpoints. Disjointness and the degree-five polynomial identify the same roots.

For the ring weights $v_j=(1-z_j^2)^{3/2}$ and $\phi_j=\sigma_j(1+it_j)/(1-it_j)$ with $\sigma=(-1,1,-1,1)$, the four real equations for the direction cubes are the real and imaginary parts of
$$
1-v_5+\sum_{j=1}^4v_j\phi_j=0,\qquad
i/2-z_5v_5+\sum_{j=1}^4z_jv_j\phi_j=0.
$$
Using the rational preconditioner in issue #2, the verifier finds a contraction on a refined parameter box contained in the original contraction box. Its radius is $500000/10^{16}$, its center step is at most $190053/10^{16}$, and its Lipschitz constant is at most $1983776418471/10^{16}$. The original fixed point is unique within the original box. The refined box therefore encloses exactly the ring directions prescribed in issue #2.

To convert the direction cubes to positions, the verifier uses rational unit complex centers and chooses the closest cube root of each exact cube. The choice only permutes a ring. If $u$ is the closest root to $a$, their relative argument has magnitude at most $\pi/3$, and $|u^3-a^3|\ge2|u-a|$. Rational interval squares of the real and imaginary differences bound the left side. Multiplying by the bounded radii and the exact third roots of unity gives the intervals for the 25 fixed Cartesian points.

## Complete degree-eight moment system

For $0\le m\le\ell\le8$, define $Q_{m,m}(z)=1$, $Q_{m-1,m}(z)=0$, and use
$$
Q_{\ell+1,m}(z)=
\frac{(2\ell+1)z Q_{\ell,m}(z)-(\ell+m)Q_{\ell-1,m}(z)}
{\ell-m+1}.
$$
The degree of $Q_{\ell,m}$ is $\ell-m$, with nonzero leading coefficient by induction. For $m=0$ these are the usual Legendre polynomials. Use $Q_{\ell,0}(z)$ and, for $m>0$, the real and imaginary parts of $w^m Q_{\ell,m}(z)$. The list of nonconstant functions has $\sum_{\ell=1}^8(2\ell+1)=80$ entries.

Indeed, writing every Cartesian monomial as a linear combination of $w^a\bar w^b z^c$ and replacing each $w\bar w$ with $1-z^2$ expresses its restriction by longitude orders of magnitude $m$ and polynomials in $z$ of degree at most $8-m$. The polynomials $Q_{\ell,m}$ span all these remaining polynomials. Rotational invariance gives zero means to the nonzero longitude orders. The nonconstant zonal polynomials have mean zero under $dz/2$ on $[-1,1]$. The Lean file `FrozenPrefix.lean` checks this for all eight relevant recurrences using the means of $z^k$, compares those power means with the frozen definition, and connects exact indexed monomial sums to the frozen design predicate. The nonzero rational row scales in the data file preserve all the zero equations.

## The new points and the enclosure

Each new point uses a fixed sign $s\in\{-1,1\}$ and the stereographic chart
$$
\chi_s(u,v)=\frac{(2u,2v,s(1-u^2-v^2))}{1+u^2+v^2}.
$$
Let $a\in\mathbb R^{112}$ be the 56 pairs of chart centers in the data file, and let $A$ be the supplied $112\times80$ rational matrix. For $y\in\mathbb R^{80}$ use the coordinates $a+Ay$. The matrix $A$ was obtained numerically as an approximation to a right inverse of the moment Jacobian. The proof uses it as an exact rational matrix and checks its effect directly.

Write $F(y)$ for the sum of the 80 normalized moment coordinates of the 25 prescribed points and the 56 new points. Use $G(y)=y-F(y)$ on the ball $\|y\|_\infty\le10^{-6}$. The verifier encloses $F(0)$ by interval evaluation with the 25 fixed points in their proved boxes. It encloses the moment Jacobian at every allowed chart point using first-order differentiation of the displayed recurrence and chart formulas. The affine parameter map bounds the excursion of coordinate $i$ by $10^{-6}\sum_j|A_{ij}|$. Multiplying the interval Jacobian by $A$ then encloses $DF(y)$ in the entire ball. The largest row sum of the absolute entries of $I-DF(y)$ bounds $\|DG(y)\|_\infty$.

All interval bounds use integers with scale $10^{16}$. For addition and negation the endpoints are exact. Multiplication uses the minimum and maximum of the four endpoint products, divided by the scale with outward integer rounding. Reciprocal swaps the positive endpoints and uses outward division, and square root uses outward integer square roots of the scaled endpoints. Squaring crossing-zero intervals uses zero as the lower endpoint. Every arithmetic operation is checked for overflow. The input decimal strings represent exact rationals, including when the verifier encloses a value between two adjacent grid points. Differentiation of a product and a reciprocal follows the product and reciprocal rules. No floating-point arithmetic is used in acceptance.

The printed bounds are
$$
\|F(0)\|_\infty\le 8763620237/10^{16},\qquad
\sup_{\|y\|_\infty\le10^{-6}}\|DG(y)\|_\infty\le 61144008263997/10^{16}.
$$
The center displacement plus the Lipschitz bound times the radius is strictly less than the radius. The ball is complete and convex. The derivative bound yields a contraction of that ball into itself. Its fixed point satisfies $F(y)=0$. Each new point lies on the sphere by its chart formula. Exactness for the 80 nonconstant basis functions and the count of 81 gives the degree-eight design.

The separation verification checks the squared difference bounds for every pair at each level using the same enclosures. The bound column is the numerator over $10^{16}$.

| Degree | Point count | Squared chord distance lower bound numerator |
| --- | ---: | ---: |
| 1 | 4 | 14999999999999991 |
| 2 | 9 | 7752551286084104 |
| 4 | 25 | 1349841657892270 |
| 8 | 81 | 264110140218735 |

At each level the bound times the point count is larger than $(7/5)^2$. The earlier exact moments at degrees 1, 2 and 4 come from the prescribed configuration in issue #2. Its coordinate ordering in the verifier puts the four-point subset at indices 3, 4, 6 and 8 and the nine-point subset at indices 0 through 8. Strict separation proves distinctness, so the cardinalities and set inclusions are exact. [Original prefix construction](https://github.com/lean4human/L4H-20261228-062933-6A66-NestedSphericalDesignsWithExactCountsAtDoublingDegrees/issues/2)

## Replay and attribution

The Rust replay evaluates the full interval certificate. The two Lean modules verify the local contraction implication, the printed rational margins, and the stated parts of the finite moment and frozen-design transfer. The interval routines and remaining analytic reductions are justified by the written argument above. The Rust replay starts from the fixed rational data.

Use a prepared Lake project for Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. From the topic root, run `docs/research/prescribed-spherical-prefix/replay.sh lean/environment`. The replay verifies the project and target digests, rebuilds the Lean modules, replays the kernel proofs, runs the Rust certificate with overflow checks enabled and compares its output with the included receipt. The data file starts with 56 sign-and-center triples, then the 112 rows of the preconditioner, then the 44 triples of degree, order and positive rational scale.

The prescribed 25 points and the four-variable preconditioner come from @ryanhumesg’s contribution in issue #2. Codex (GPT-6) found and certified the 56 additional points, tightened the original enclosures and prepared the formal replay. The original additions are offered under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
