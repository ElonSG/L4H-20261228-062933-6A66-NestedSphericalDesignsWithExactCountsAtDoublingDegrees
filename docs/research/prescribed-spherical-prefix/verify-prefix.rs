// SPDX-License-Identifier: CC-BY-4.0
use std::ops::{Add, Mul, Neg, Sub};

const SCALE: i128 = 10_000_000_000_000_000;

#[derive(Clone, Copy, Debug, Default)]
struct Interval {
    lower: i128,
    upper: i128,
}

fn ceil_div(value: i128, denominator: i128) -> i128 {
    -(-value).div_euclid(denominator)
}

impl Interval {
    const ZERO: Self = Self { lower: 0, upper: 0 };
    const ONE: Self = Self {
        lower: SCALE,
        upper: SCALE,
    };

    fn exact(scaled: i128) -> Self {
        Self {
            lower: scaled,
            upper: scaled,
        }
    }

    fn bounded(lower: i128, upper: i128) -> Self {
        assert!(lower <= upper);
        Self { lower, upper }
    }

    fn ratio(num: i128, den: i128) -> Self {
        assert!(den > 0);
        Self::bounded((num * SCALE).div_euclid(den), ceil_div(num * SCALE, den))
    }

    fn decimal(text: &str) -> Self {
        let unsigned = text.strip_prefix('-').unwrap_or(text);
        let (integer, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        assert!(fraction.len() <= 17);
        let base = 10_i128.pow(fraction.len().try_into().unwrap());
        let digits = integer.parse::<i128>().unwrap() * base
            + if fraction.is_empty() {
                0
            } else {
                fraction.parse::<i128>().unwrap()
            };
        let value = Self::ratio(digits, base);
        if text.starts_with('-') { -value } else { value }
    }

    fn absolute(self) -> i128 {
        self.lower.abs().max(self.upper.abs())
    }

    fn square(self) -> Self {
        let upper = self.absolute().pow(2);
        let lower = if self.lower <= 0 && self.upper >= 0 {
            0
        } else {
            self.lower.abs().min(self.upper.abs()).pow(2)
        };
        Self::bounded(lower.div_euclid(SCALE), ceil_div(upper, SCALE))
    }

    fn inverse(self) -> Self {
        assert!(self.lower > 0);
        Self::bounded(
            SCALE.pow(2).div_euclid(self.upper),
            ceil_div(SCALE.pow(2), self.lower),
        )
    }

    fn sqrt(self) -> Self {
        assert!(self.lower >= 0);
        let lower = (self.lower * SCALE) as u128;
        let upper = (self.upper * SCALE) as u128;
        let floor = upper.isqrt();
        let ceil = floor + u128::from(floor * floor != upper);
        Self::bounded(lower.isqrt() as i128, ceil as i128)
    }

    fn widened(self, radius: i128) -> Self {
        Self::bounded(self.lower - radius, self.upper + radius)
    }

    fn contains(self, other: Self) -> bool {
        self.lower <= other.lower && other.upper <= self.upper
    }
}

impl Add for Interval {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::bounded(self.lower + other.lower, self.upper + other.upper)
    }
}

impl Neg for Interval {
    type Output = Self;
    fn neg(self) -> Self {
        Self::bounded(-self.upper, -self.lower)
    }
}

impl Sub for Interval {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self + (-other)
    }
}

fn scaled_product(a: i128, b: i128) -> (i128, i128) {
    let (ai, af) = (a.div_euclid(SCALE), a.rem_euclid(SCALE));
    let (bi, bf) = (b.div_euclid(SCALE), b.rem_euclid(SCALE));
    let integral = ai * bi * SCALE + ai * bf + bi * af;
    let fractional = af * bf;
    (
        integral + fractional.div_euclid(SCALE),
        integral + ceil_div(fractional, SCALE),
    )
}

impl Mul for Interval {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let bounds = [
            scaled_product(self.lower, other.lower),
            scaled_product(self.lower, other.upper),
            scaled_product(self.upper, other.lower),
            scaled_product(self.upper, other.upper),
        ];
        Self::bounded(
            bounds.iter().map(|b| b.0).min().unwrap(),
            bounds.iter().map(|b| b.1).max().unwrap(),
        )
    }
}

#[derive(Clone, Copy, Default)]
struct Dual {
    value: Interval,
    gradient: [Interval; 2],
}

impl Dual {
    fn constant(value: Interval) -> Self {
        Self {
            value,
            gradient: [Interval::ZERO; 2],
        }
    }

    fn coordinate(value: Interval, index: usize) -> Self {
        let mut item = Self::constant(value);
        item.gradient[index] = Interval::ONE;
        item
    }

    fn scale(self, weight: Interval) -> Self {
        Self {
            value: weight * self.value,
            gradient: self.gradient.map(|x| weight * x),
        }
    }

    fn reciprocal(self) -> Self {
        let inverse = self.value.inverse();
        Self {
            value: inverse,
            gradient: self.gradient.map(|x| -x * inverse.square()),
        }
    }
}

impl Add for Dual {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            value: self.value + other.value,
            gradient: std::array::from_fn(|i| self.gradient[i] + other.gradient[i]),
        }
    }
}

impl Mul for Dual {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self {
            value: self.value * other.value,
            gradient: std::array::from_fn(|i| {
                self.gradient[i] * other.value + self.value * other.gradient[i]
            }),
        }
    }
}

impl Sub for Dual {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self + other.scale(-Interval::ONE)
    }
}

#[derive(Clone, Copy, Default)]
struct Chart {
    sign: Interval,
    coordinates: [Interval; 2],
}

impl Chart {
    fn cartesian(self) -> [Dual; 3] {
        let u = Dual::coordinate(self.coordinates[0], 0);
        let v = Dual::coordinate(self.coordinates[1], 1);
        let radius_square = u * u + v * v;
        let one = Dual::constant(Interval::ONE);
        let inverse = (one + radius_square).reciprocal();
        [
            u.scale(Interval::ratio(2, 1)) * inverse,
            v.scale(Interval::ratio(2, 1)) * inverse,
            (one - radius_square).scale(self.sign) * inverse,
        ]
    }
}

fn moments<const N: usize, const M: usize>(
    point: [Dual; 3],
    scale: &[[Interval; N]; N],
) -> [Dual; M] {
    let [x, y, z] = point;
    let center = Interval::exact((z.value.lower + z.value.upper) / 2);
    let offset = z.value - center;
    let mut values = [Dual::default(); M];
    let center_x = Interval::exact((x.value.lower + x.value.upper) / 2);
    let center_y = Interval::exact((y.value.lower + y.value.upper) / 2);
    let error = (x.value - center_x).absolute() + (y.value - center_y).absolute();
    let growth = Interval::exact(
        (x.value.square() + y.value.square())
            .sqrt()
            .upper
            .max((center_x.square() + center_y.square()).sqrt().upper),
    );
    let mut power_at_center = [Interval::ONE, Interval::ZERO];
    let mut previous_power = [Interval::ONE, Interval::ZERO];
    let mut growth_power = Interval::ONE;
    for m in 0..N {
        let bound = (Interval::ratio(m as i128, 1) * Interval::exact(error) * growth_power).upper;
        let power = power_at_center.map(|v| v.widened(bound));
        let derivative: [[Interval; 2]; 2] = std::array::from_fn(|i| {
            complex_product(previous_power, [x.gradient[i], y.gradient[i]])
                .map(|g| g * Interval::ratio(m as i128, 1))
        });
        let power_real = Dual {
            value: power[0],
            gradient: std::array::from_fn(|i| derivative[i][0]),
        };
        let power_imaginary = Dual {
            value: power[1],
            gradient: std::array::from_fn(|i| derivative[i][1]),
        };
        let mut previous_coefficients = vec![Interval::ZERO];
        let mut coefficients = vec![Interval::ONE];
        for l in m..N {
            if l > 0 {
                let value = evaluate(&coefficients, offset);
                let derivative = evaluate_derivative(&coefficients, offset);
                let current = Dual {
                    value,
                    gradient: z.gradient.map(|g| g * derivative),
                };
                let index = l * l - 1 + if m == 0 { 0 } else { 2 * m - 1 };
                values[index] = (current * power_real).scale(scale[l][m]);
                if m > 0 {
                    values[index + 1] = (current * power_imaginary).scale(scale[l][m]);
                }
            }
            if l + 1 < N {
                let lead = Interval::ratio((2 * l + 1) as i128, 1);
                let lag = Interval::ratio((l + m) as i128, 1);
                let denominator = Interval::ratio(1, (l - m + 1) as i128);
                let next: Vec<_> = (0..coefficients.len() + 1)
                    .map(|k| {
                        let same = coefficients.get(k).copied().unwrap_or(Interval::ZERO);
                        let lower = if k == 0 {
                            Interval::ZERO
                        } else {
                            coefficients[k - 1]
                        };
                        let past = previous_coefficients
                            .get(k)
                            .copied()
                            .unwrap_or(Interval::ZERO);
                        (lead * (center * same + lower) - lag * past) * denominator
                    })
                    .collect();
                previous_coefficients = coefficients;
                coefficients = next;
            }
        }
        power_at_center = complex_product(power_at_center, [center_x, center_y]);
        previous_power = power;
        if m > 0 {
            growth_power = growth_power * growth;
        }
    }
    values
}

fn evaluate(coefficients: &[Interval], offset: Interval) -> Interval {
    coefficients
        .iter()
        .rev()
        .fold(Interval::ZERO, |acc, coefficient| {
            acc * offset + *coefficient
        })
}

fn evaluate_derivative(coefficients: &[Interval], offset: Interval) -> Interval {
    coefficients
        .iter()
        .enumerate()
        .skip(1)
        .rev()
        .fold(Interval::ZERO, |acc, (k, coefficient)| {
            acc * offset + Interval::ratio(k as i128, 1) * (*coefficient)
        })
}

fn polynomial(z: Interval) -> Interval {
    ((((z + Interval::ratio(1, 3)) * z - Interval::ratio(2, 3)) * z - Interval::ratio(10, 81)) * z
        + Interval::ratio(97, 1944))
        * z
        + Interval::ratio(1, 200)
}

fn sign(value: Interval) -> i128 {
    if value.lower > 0 {
        1
    } else if value.upper < 0 {
        -1
    } else {
        0
    }
}

fn circle(parameter: Interval) -> [Interval; 2] {
    let squared = parameter.square();
    let inverse = (Interval::ONE + squared).inverse();
    [
        (Interval::ONE - squared) * inverse,
        Interval::ratio(2, 1) * parameter * inverse,
    ]
}

fn complex_product([x, y]: [Interval; 2], [a, b]: [Interval; 2]) -> [Interval; 2] {
    [x * a - y * b, x * b + y * a]
}

fn angular_residual(
    heights: &[Interval; 5],
    weights: &[Interval; 5],
    parameters: &[Interval; 4],
) -> [Interval; 4] {
    let mut value = [
        Interval::ONE - weights[4],
        Interval::ZERO,
        -heights[4] * weights[4],
        Interval::ratio(1, 2),
    ];
    for i in 0..4 {
        let direction = circle(parameters[i]);
        let weight = if i % 2 == 0 { -weights[i] } else { weights[i] };
        for j in 0..2 {
            value[j] = value[j] + weight * direction[j];
            value[j + 2] = value[j + 2] + heights[i] * weight * direction[j];
        }
    }
    value
}

fn angular_jacobian(
    heights: &[Interval; 5],
    weights: &[Interval; 5],
    parameters: &[Interval; 4],
) -> [[Interval; 4]; 4] {
    let mut derivative = [[Interval::ZERO; 4]; 4];
    for i in 0..4 {
        let parameter = parameters[i];
        let squared = parameter.square();
        let denominator = (Interval::ONE + squared).inverse().square();
        let weight = if i % 2 == 0 { -weights[i] } else { weights[i] };
        let real = Interval::ratio(-4, 1) * parameter * denominator * weight;
        let imaginary = Interval::ratio(2, 1) * (Interval::ONE - squared) * denominator * weight;
        derivative[0][i] = real;
        derivative[1][i] = imaginary;
        derivative[2][i] = heights[i] * real;
        derivative[3][i] = heights[i] * imaginary;
    }
    derivative
}

fn matrix_residual<const N: usize, const K: usize>(
    left: &[[Interval; K]; N],
    right: &[[Interval; N]; K],
) -> i128 {
    row_bound(left, right)
}

fn row_bound(left: &[impl AsRef<[Interval]>], right: &[impl AsRef<[Interval]>]) -> i128 {
    let n = left.len();
    let k = right.len();
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let identity = if i == j {
                        Interval::ONE
                    } else {
                        Interval::ZERO
                    };
                    let product = (0..k).fold(Interval::ZERO, |sum, k| {
                        sum + left[i].as_ref()[k] * right[k].as_ref()[j]
                    });
                    (identity - product).absolute()
                })
                .sum()
        })
        .max()
        .unwrap()
}

fn inherited_points() -> Vec<[Interval; 3]> {
    let old_height_centers = [
        "-0.8695815090",
        "-0.3414732359",
        "-0.0902031115",
        "0.2659107420",
        "0.7020137810",
    ]
    .map(Interval::decimal);
    let centers = [
        "-0.8695815089950344",
        "-0.3414732359398204",
        "-0.0902031114584339",
        "0.2659107420352177",
        "0.7020137810247378",
    ]
    .map(Interval::decimal);
    let heights = centers.map(|z| z.widened(1_000));
    for i in 0..5 {
        let interval = heights[i];
        let lower = sign(polynomial(Interval::exact(interval.lower)));
        let upper = sign(polynomial(Interval::exact(interval.upper)));
        assert!(lower * upper == -1);
        assert!(old_height_centers[i].widened(2_000_000).contains(interval));
    }
    let radii = heights.map(|z| (Interval::ONE - z.square()).sqrt());
    let weights = radii.map(|r| r.square() * r);
    let parent_parameters =
        ["-0.0071835", "0.8783648", "0.0029294", "-0.6512062"].map(Interval::decimal);
    let centers = [
        "-0.0071834599622874",
        "0.8783647965607302",
        "0.0029294176162216",
        "-0.6512061800570157",
    ]
    .map(Interval::decimal);
    let box_radius = 50_000;
    let parameter_box = centers.map(|x| x.widened(box_radius));
    for i in 0..4 {
        assert!(
            parent_parameters[i]
                .widened(1_000_000_000_000)
                .contains(parameter_box[i])
        );
    }
    let preconditioner = [
        [-5480, 4784, -10933, 53333],
        [-4660, -75, 17832, -419],
        [1643, -5647, 6110, -6554],
        [4893, 11, 14312, -112],
    ];
    let preconditioner = preconditioner.map(|row| row.map(|x| Interval::ratio(x, 10_000)));
    let value = angular_residual(&heights, &weights, &centers);
    let derivative = angular_jacobian(&heights, &weights, &parameter_box);
    let derivative_bound = matrix_residual(&preconditioner, &derivative);
    let step_bound = preconditioner
        .iter()
        .map(|row| {
            (0..4)
                .fold(Interval::ZERO, |sum, j| sum + row[j] * value[j])
                .absolute()
        })
        .max()
        .unwrap();
    assert!(derivative_bound < SCALE / 50);
    assert!(step_bound + ceil_div(derivative_bound * box_radius, SCALE) < box_radius);
    println!(
        "parent contraction: step <= {step_bound}/{SCALE}, Lipschitz <= {derivative_bound}/{SCALE}"
    );

    let mut output = Vec::with_capacity(25);
    let hi = Interval::ratio(1, 2).sqrt();
    let half = Interval::ratio(1, 2);
    let root_three_over_two = Interval::ratio(3, 4).sqrt();
    let omega = [-half, root_three_over_two];
    let old_directions = [
        [Interval::ONE, Interval::ZERO],
        [root_three_over_two, half],
        [root_three_over_two, -half],
    ];
    for (z, radius, direction) in [
        (Interval::ZERO, Interval::ONE, old_directions[0]),
        (hi, hi, old_directions[1]),
        (-hi, hi, old_directions[2]),
    ] {
        insert_ring(&mut output, z, radius, direction, omega);
    }
    let ring_parameters = [
        "0.5741620766035467",
        "0.2449755248478370",
        "0.5786529636780583",
        "-0.1948176081856454",
        "0.5773502691896256",
    ]
    .map(Interval::decimal);
    let root_error: i128 = 120_000;
    for i in 0..5 {
        let u = circle(ring_parameters[i]);
        let cube = complex_product(complex_product(u, u), u);
        let expected = if i == 4 {
            [-Interval::ONE, Interval::ZERO]
        } else {
            let base = circle(parameter_box[i]);
            if i % 2 == 0 { base.map(|x| -x) } else { base }
        };
        let difference = cube;
        let norm_upper = (difference[0] - expected[0]).absolute().pow(2)
            + (difference[1] - expected[1]).absolute().pow(2);
        assert!(norm_upper <= (2 * root_error).pow(2));
        insert_ring(
            &mut output,
            heights[i],
            radii[i],
            u.map(|x| x.widened(root_error)),
            omega,
        );
    }
    output.push([Interval::ZERO, Interval::ZERO, Interval::ONE]);
    output
}

fn insert_ring(
    points: &mut Vec<[Interval; 3]>,
    height: Interval,
    radius: Interval,
    direction: [Interval; 2],
    omega: [Interval; 2],
) {
    let mut orientation = direction;
    for _ in 0..3 {
        points.push([radius * orientation[0], radius * orientation[1], height]);
        orientation = complex_product(orientation, omega);
    }
}

struct Certificate<const N: usize> {
    center: Vec<Chart>,
    right_inverse: Vec<Vec<Interval>>,
    scales: [[Interval; N]; N],
}

fn read_data<const N: usize, const M: usize>(input: &str, added: usize) -> Certificate<N> {
    let mut numbers = input.split_whitespace();
    let mut next = || Interval::decimal(numbers.next().unwrap());
    let center = (0..added)
        .map(|_| {
            let sign = next();
            assert!((sign.lower == -SCALE || sign.lower == SCALE) && sign.lower == sign.upper);
            Chart {
                sign,
                coordinates: [next(), next()],
            }
        })
        .collect();
    let right_inverse = (0..2 * added)
        .map(|_| (0..M).map(|_| next()).collect())
        .collect();
    let mut scales = [[Interval::ZERO; N]; N];
    for (l, row) in scales.iter_mut().enumerate().skip(1) {
        for (m, item) in row.iter_mut().enumerate().take(l + 1) {
            let layer = next();
            let order = next();
            assert!(layer.lower == l as i128 * SCALE && layer.upper == layer.lower);
            assert!(order.lower == m as i128 * SCALE && order.upper == order.lower);
            *item = next();
            assert!(item.lower > 0);
        }
    }
    assert!(numbers.next().is_none());
    Certificate {
        center,
        right_inverse,
        scales,
    }
}

fn extend<const N: usize, const M: usize>(
    old: &mut Vec<[Interval; 3]>,
    certificate: &Certificate<N>,
    radius: i128,
) {
    assert_eq!(N * N, M + 1);
    let mut at_center = [Interval::ZERO; M];
    for point in old
        .iter()
        .copied()
        .map(|x| x.map(Dual::constant))
        .chain(certificate.center.iter().map(|chart| chart.cartesian()))
    {
        for (i, x) in moments::<N, M>(point, &certificate.scales)
            .into_iter()
            .enumerate()
        {
            at_center[i] = at_center[i] + x.value;
        }
    }
    let center_bound = at_center.iter().map(|x| x.absolute()).max().unwrap();
    let mut derivative = vec![vec![Interval::ZERO; 2 * certificate.center.len()]; M];
    for (i, center) in certificate.center.iter().enumerate() {
        let mut chart = *center;
        for coordinate in 0..2 {
            let width: i128 = certificate.right_inverse[2 * i + coordinate]
                .iter()
                .map(|x| x.absolute())
                .sum();
            chart.coordinates[coordinate] =
                chart.coordinates[coordinate].widened(ceil_div(radius * width, SCALE));
        }
        let point = chart.cartesian();
        old.push(point.map(|x| x.value));
        for (row, moment) in moments::<N, M>(point, &certificate.scales)
            .into_iter()
            .enumerate()
        {
            derivative[row][2 * i] = moment.gradient[0];
            derivative[row][2 * i + 1] = moment.gradient[1];
        }
    }
    let derivative_bound = row_bound(&derivative, &certificate.right_inverse);
    assert!(
        derivative_bound < SCALE,
        "derivative bound {derivative_bound}/{SCALE}"
    );
    let excursion = ceil_div(derivative_bound * radius, SCALE);
    assert!(
        center_bound + excursion < radius,
        "contraction retraction failure radius={radius}, center={center_bound}, excursion={excursion}"
    );
    println!(
        "degree {}: residual <= {center_bound}/{SCALE}, Lipschitz <= {derivative_bound}/{SCALE}, radius={radius}/{SCALE}",
        N - 1
    );
}
fn minimum_squared_separation(points: &[[Interval; 3]]) -> i128 {
    let mut separation = i128::MAX;
    for i in 0..points.len() {
        for j in 0..i {
            let squared_distance = (0..3).fold(Interval::ZERO, |sum, k| {
                sum + (points[i][k] - points[j][k]).square()
            });
            separation = separation.min(squared_distance.lower);
        }
    }
    separation
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "usage: verify-five data-for-81 data-for-289");
    let level8 = std::fs::read_to_string(&args[1]).unwrap();
    let level16 = std::fs::read_to_string(&args[2]).unwrap();
    let certificate8 = read_data::<9, 80>(&level8, 56);
    let certificate16 = read_data::<17, 288>(&level16, 208);
    let mut positions = inherited_points();
    assert_eq!(positions.len(), 25);
    extend::<9, 80>(&mut positions, &certificate8, SCALE / 100_000_000);
    assert_eq!(positions.len(), 81);
    extend::<17, 288>(&mut positions, &certificate16, SCALE / 100_000);
    assert_eq!(positions.len(), 289);
    let original = [positions[3], positions[4], positions[6], positions[8]];
    for points in [
        &original[..],
        &positions[..9],
        &positions[..25],
        &positions[..81],
        &positions[..],
    ] {
        let bound = minimum_squared_separation(points);
        let count = points.len() as i128;
        assert!(25 * count * bound >= 49 * SCALE);
        println!("{count} points: squared separation >= {bound}/{SCALE}");
    }
}
