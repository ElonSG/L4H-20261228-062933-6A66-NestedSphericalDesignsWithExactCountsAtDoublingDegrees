# Exact nested spherical designs through degree sixteen

The prescribed 25 points in the opening of [topic issue #2](https://github.com/lean4human/L4H-20261228-062933-6A66-NestedSphericalDesignsWithExactCountsAtDoublingDegrees/issues/2) extend to the exact 81-point design in the previous attachment and then to a spherical 16-design of exactly 289 distinct points. The five strictly nested levels have degrees $1,2,4,8,16$ and point counts $4,9,25,81,289$. They satisfy the frozen separation condition with the common constant $\gamma=7/5$. The finite prefix starts at degree one. The infinite-chain question remains open. [Prior 81-point result](https://github.com/lean4human/L4H-20261228-062933-6A66-NestedSphericalDesignsWithExactCountsAtDoublingDegrees/issues/2#issuecomment-8240061160) · [Xiao and Zhuang, §6](https://arxiv.org/pdf/2612.15877v1#page=22)

## The fixed first four levels

The prior attachment identified the 25 points by the roots of a degree-five height polynomial, a four-variable angular contraction and the exact nine-point design plus the prescribed north pole. The new verifier uses the same polynomial, angular equations and original preconditioner. Every refined height bracket is contained in its original bracket and has strict opposite endpoint signs. The refined angular box has radius $5\cdot 10^{-12}$, lies inside the original box, and contracts with center step and Lipschitz bounds $19063/10^{16}$ and $1983771740437/10^{16}$. Thus it encloses the same unique angular solution. The conversion from cube directions to ring coordinates uses the closest cube root, as in the prior attachment.

The degree-eight data are byte-for-byte the prior data. For that same 80-dimensional residual map, the new verifier uses the narrower sup-norm parameter ball of radius $10^{-8}$ about zero, contained in the prior ball of radius $10^{-6}$. The new certificate gives center bound $50286052/10^{16}$ and Lipschitz bound $158160466328/10^{16}$. Its fixed point is the prior fixed point by uniqueness. In particular all 81 points remain fixed for the next extension.

## Degree-sixteen moment system

For $0\le m\le\ell\le16$, define $Q_{m,m}(z)=1$, $Q_{m-1,m}(z)=0$, and use
$$
Q_{\ell+1,m}(z)=
\frac{(2\ell+1)zQ_{\ell,m}(z)-(\ell+m)Q_{\ell-1,m}(z)}{\ell-m+1}.
$$
The polynomials for each $m$ have degrees $\ell-m$ and nonzero leading coefficients. As in the 81-point construction, use $Q_{\ell,0}(z)$ for $m=0$ and the real and imaginary parts of $w^mQ_{\ell,m}(z)$ for $w=x+iy$ and $m>0$. With the constant removed, the list has $\sum_{\ell=1}^{16}(2\ell+1)=288$ entries. These functions span the nonconstant part of the degree-sixteen polynomial restrictions. Indeed any complex monomial $w^a\bar w^b z^c$ on the sphere reduces using $w\bar w=1-z^2$ to one longitude order times a polynomial in $z$. The $Q_{\ell,m}$ of that order span all allowable remaining degrees. Rotational invariance gives zero means at nonzero longitude orders. The degree-zero longitude order uses the zero means of the nonconstant Legendre polynomials for the uniform axial measure $dz/2$ on $[-1,1]$. The Lean replay checks those 16 zonal means by rational recurrence and matches the axial power means to the frozen definition. The small nonzero rational scales stored in the data leave all zero-moment equations unchanged.

The data give 208 signs and chart centers $a\in\mathbb R^{416}$, together with a rational $416\times288$ matrix $A$. The chart at $(u,v)$ with sign $s$ is
$$
\chi_s(u,v)=\frac{(2u,2v,s(1-u^2-v^2))}{1+u^2+v^2}.
$$
At correction $y$, the actual chart coordinates are $a+Ay$. Let $F(y)$ be the sum of the 288 scaled moment functions over the 81 fixed points and the 208 chart points. The interval verifier gives
$$
\|F(0)\|_\infty \le \frac{74796284124}{10^{16}},\qquad
\sup_{\|y\|_\infty\le10^{-5}}\|I-DF(y)\|_\infty \le \frac{609431781909272}{10^{16}}.
$$
The center bound plus the derivative bound times $10^{-5}$ is strictly less than $10^{-5}$. Therefore $y\mapsto y-F(y)$ has a fixed point in that ball. At the fixed point all moments vanish. The charts give unit vectors exactly, and the separation bounds below ensure that the point count and unit weights give the required design.

## Bounds used in the replay

The verifier applies the same fixed-point method to both extensions. To keep high-degree evaluation widths small, it expands each $Q_{\ell,m}$ in powers of $z-z_0$ about a rational center. In the displayed recurrence, multiplication by $z$ sends coefficients $c_k$ to $z_0c_k+c_{k-1}$. Horner evaluation encloses the resulting polynomial and its derivative on the actual axial interval. For $w=x+iy$ and a rational center $w_0$, it encloses powers using
$$
|w^m-w_0^m|\le m\,|w-w_0|\,\max(|w|,|w_0|)^{m-1}
\quad (m\ge1).
$$
The bound follows by factoring the difference of powers. The interval derivative uses $m w^{m-1} w'$. The product and quotient rules then enclose the full chart Jacobian. Multiplying that enclosure by the exact supplied matrix $A$ and taking absolute row sums bounds the derivative of $y-F(y)$.

Acceptance uses checked integer intervals with scale $10^{16}$. Products are rounded outward. To prevent an oversized intermediate, for scaled integers $a,b$ the code writes $a=a_iS+a_f$, $b=b_iS+b_f$ with $S=10^{16}$ and $0\le a_f,b_f<S$. It computes the integer terms of $ab/S$ exactly and rounds only $a_fb_f/S$. Square-root and positive reciprocal endpoints are likewise rounded outward. This arithmetic, the polynomial bounds and the two contractions give the following squared chord distance lower bounds for every pair at each level. The last column is a numerator over $10^{16}$.

| Degree | Count | Squared chord distance lower bound numerator |
| --- | ---: | ---: |
| 1 | 4 | 14999999999999991 |
| 2 | 9 | 7752551286084104 |
| 4 | 25 | 1349841671993162 |
| 8 | 81 | 264111705353300 |
| 16 | 289 | 94495161287624 |

Multiplying the squared bounds by their point counts gives a number strictly larger than $(7/5)^2$ on every row, including the final row. The levels thus have distinct points and the same normalization as the frozen Lean target. The moments of the first three levels are those of the original issue construction.

## Replay

Use a prepared Lake project for Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. From the topic root run `docs/research/prescribed-spherical-prefix/replay.sh lean/environment`. The script checks the environment, target and certificate digests, then runs the Lean kernel replay and the checked-integer Rust verifier. The latter reads both fixed data files and compares its result to the included receipt. Each data file gives the sign-and-center triples, the rows of the rational parameter matrix and the degree-order-scale triples for its extension.

The complete interval calculations are executed in Rust. The Lean modules check the contraction implication, the printed scalar bounds, the zonal moment recurrence, the normalized axial power means, and the indexed conversion to the frozen design predicate. The remaining reductions are supplied by the written argument.

The prescribed 25 points and the four-variable preconditioner come from @ryanhumesg’s contribution in issue #2. Codex (GPT-6) developed and certified the two subsequent extensions. The original additions are offered under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
