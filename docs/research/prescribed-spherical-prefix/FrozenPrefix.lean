-- SPDX-License-Identifier: CC-BY-4.0
import SphereTarget
import Mathlib.Data.Fintype.Card
import Mathlib.Tactic.NormNum

namespace SphericalPrefix

theorem indexed_to_design {n t : ℕ} (p : Fin n → XZPoint) (hp : Function.Injective p)
    (hunit : ∀ j, ∑ i : Fin 3, p j i ^ 2 = 1)
    (hmom : ∀ a b c : ℕ, a + b + c ≤ t →
      (∑ j, p j 0 ^ a * p j 1 ^ b * p j 2 ^ c) = (n : ℝ) * xzMean a b c) :
    let X := Finset.univ.image p
    X.card = n ∧ xzDesign t X := by
  classical
  have hcard : (Finset.univ.image p).card = n := by
    rw [Finset.card_image_of_injective _ hp, Finset.card_univ, Fintype.card_fin]
  refine ⟨hcard, ?_, ?_⟩
  · intro x hx
    obtain ⟨j, _, rfl⟩ := Finset.mem_image.mp hx
    exact hunit j
  · intro a b c h
    simpa only [Finset.sum_image hp.injOn, hcard] using (hmom a b c h)

/-- Coefficients of the unnormalized zonal polynomials used by the replay. -/
private def axialCoefficient : ℕ → ℕ → Rat
  | 0, k => if k = 0 then 1 else 0
  | 1, k => if k = 1 then 1 else 0
  | l+2, k =>
      let lower := if k = 0 then 0 else axialCoefficient (l+1) (k-1)
      (((2*l+3 : ℕ) : Rat)*lower - ((l+1 : ℕ) : Rat)*axialCoefficient l k) /
        ((l+2 : ℕ) : Rat)

private def axialMean (k : ℕ) : Rat := if k % 2 = 0 then 1 / ((k+1 : ℕ) : Rat) else 0

private def axialPolynomialMean (l : ℕ) : Rat :=
  ((List.range (l+1)).map fun k => axialCoefficient l k * axialMean k).sum

theorem axial_moment_check :
    ((List.range 16).all fun j => axialPolynomialMean (j+1) == 0) = true := by decide +kernel

theorem axial_mean_matches_frozen :
    ∀ k : Fin 17, (axialMean k.val : ℝ) = xzMean 0 0 k.val := by
  intro k
  have h := k.isLt
  have cases : k.val = 0 ∨ k.val = 1 ∨ k.val = 2 ∨ k.val = 3 ∨ k.val = 4 ∨
      k.val = 5 ∨ k.val = 6 ∨ k.val = 7 ∨ k.val = 8 ∨ k.val = 9 ∨ k.val = 10 ∨
      k.val = 11 ∨ k.val = 12 ∨ k.val = 13 ∨ k.val = 14 ∨ k.val = 15 ∨ k.val = 16 := by omega
  rcases cases with hk | hk | hk | hk | hk | hk | hk | hk | hk | hk | hk | hk | hk | hk | hk | hk | hk <;>
    norm_num [hk, axialMean, xzMean, Nat.doubleFactorial]

#print axioms indexed_to_design
#print axioms axial_moment_check
#print axioms axial_mean_matches_frozen

end SphericalPrefix
