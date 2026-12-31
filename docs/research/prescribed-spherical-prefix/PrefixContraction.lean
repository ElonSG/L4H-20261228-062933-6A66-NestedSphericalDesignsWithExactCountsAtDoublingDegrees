-- SPDX-License-Identifier: CC-BY-4.0
import Mathlib.Analysis.Calculus.MeanValue
import Mathlib.Topology.MetricSpace.Contracting
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.NormNum

namespace SphericalPrefix

open Metric Set

/-- A Lipschitz residual map with a certified center margin has a zero in the closed ball. -/
theorem zero_of_local_contraction {E : Type*} [NormedAddCommGroup E] [NormedSpace ℝ E]
    [CompleteSpace E] (F : E → E) {r : ℝ} {q : NNReal} (hr : 0 ≤ r) (hq : q < 1)
    (hlip : LipschitzOnWith q (fun y => y - F y) (closedBall (0 : E) r))
    (hcenter : ‖F 0‖ + (q : ℝ) * r ≤ r) :
    ∃ y ∈ closedBall (0 : E) r, F y = 0 := by
  let G : E → E := fun y => y - F y
  let D : Set E := closedBall 0 r
  have hzero : (0 : E) ∈ D := by simpa [D] using hr
  have hinvariant : MapsTo G D D := by
    intro y hy
    have hdist : dist (G y) (G 0) ≤ q * dist y 0 := hlip.dist_le_mul y hy 0 hzero
    have hydr : dist y (0 : E) ≤ r := hy
    have hbase : dist (G 0) (0 : E) = ‖F 0‖ := by simp [G, dist_eq_norm]
    calc
      dist (G y) 0 ≤ dist (G y) (G 0) + dist (G 0) 0 := dist_triangle _ _ _
      _ ≤ q * dist y 0 + ‖F 0‖ := by rw [hbase]; gcongr
      _ ≤ r := by
        rw [add_comm]
        exact (add_le_add_right (mul_le_mul_of_nonneg_left hydr q.coe_nonneg) _).trans hcenter
  let : CompleteSpace D := (isClosed_closedBall (x := (0 : E)) (ε := r)).completeSpace_coe
  let : Nonempty D := ⟨⟨0,hzero⟩⟩
  have hcontract : ContractingWith q (hinvariant.restrict G D D) := by
    refine ⟨hq, ?_⟩
    intro x y
    exact hlip x.property y.property
  let y := hcontract.fixedPoint
  have hfixed : hinvariant.restrict G D D y = y := hcontract.fixedPoint_isFixedPt
  have heq : (y : E) - F (y : E) = (y : E) := congrArg Subtype.val hfixed
  refine ⟨(y : E), y.property, ?_⟩
  exact sub_eq_self.mp heq

/-- Real derivative bounds on the ball imply the Lipschitz condition used above. -/
theorem zero_of_derivative_bound {E : Type*} [NormedAddCommGroup E] [NormedSpace ℝ E]
    [CompleteSpace E] (F : E → E) {r : ℝ} {q : NNReal} (hr : 0 ≤ r) (hq : q < 1)
    (hderiv : ∀ x ∈ closedBall (0 : E) r, DifferentiableAt ℝ (fun y => y - F y) x)
    (hbound : ∀ x ∈ closedBall (0 : E) r, ‖fderiv ℝ (fun y => y - F y) x‖₊ ≤ q)
    (hcenter : ‖F 0‖ + (q : ℝ) * r ≤ r) :
    ∃ y ∈ closedBall (0 : E) r, F y = 0 :=
  zero_of_local_contraction F hr hq
    ((convex_closedBall (0 : E) r).lipschitzOnWith_of_nnnorm_fderiv_le hderiv hbound) hcenter

theorem parent_margin :
    (19063 : ℝ)/10^16 + (1983771740437/10^16)*(50000/10^16) < 50000/10^16 := by norm_num

theorem extension_margin :
    (50286052 : ℝ)/10^16 + (158160466328/10^16)*(100000000/10^16) <
      100000000/10^16 := by norm_num

theorem fifth_level_margin :
    (74796284124 : ℝ)/10^16 + (609431781909272/10^16)*(100000000000/10^16) <
      100000000000/10^16 := by norm_num

theorem separation_margins :
    (7/5 : ℝ)^2 <
      min (4*(14999999999999991/10^16))
        (min (9*(7752551286084104/10^16))
          (min (25*(1349841671993162/10^16)) (min (81*(264111705353300/10^16)) (289*(94495161287624/10^16))))) := by
  norm_num

#print axioms zero_of_derivative_bound
#print axioms parent_margin
#print axioms extension_margin
#print axioms fifth_level_margin
#print axioms separation_margins

end SphericalPrefix
