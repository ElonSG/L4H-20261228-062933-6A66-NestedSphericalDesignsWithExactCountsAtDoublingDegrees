// SPDX-License-Identifier: CC-BY-4.0
use std::ops::{Add, Mul, Neg, Sub};

const SCALE: i128 = 10_000_000_000_000_000;
const DEGREE: usize = 8;
const MOMENTS: usize = 80;
const ADDED: usize = 56;
const PARAMETERS: usize = 2 * ADDED;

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

impl Mul for Interval {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let products = [
            self.lower * other.lower,
            self.lower * other.upper,
            self.upper * other.lower,
            self.upper * other.upper,
        ];
        Self::bounded(
            products.into_iter().min().unwrap().div_euclid(SCALE),
            ceil_div(products.into_iter().max().unwrap(), SCALE),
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

fn moments(point: [Dual; 3], scale: &[[Interval; DEGREE + 1]; DEGREE + 1]) -> [Dual; MOMENTS] {
    let [x, y, z] = point;
    let mut values = [Dual::default(); MOMENTS];
    let mut power_real = Dual::constant(Interval::ONE);
    let mut power_imaginary = Dual::constant(Interval::ZERO);
    for m in 0..=DEGREE {
        let mut previous = Dual::constant(Interval::ZERO);
        let mut current = Dual::constant(Interval::ONE);
        for l in m..=DEGREE {
            if l > 0 {
                let index = l * l - 1 + if m == 0 { 0 } else { 2 * m - 1 };
                values[index] = (current * power_real).scale(scale[l][m]);
                if m > 0 {
                    values[index + 1] = (current * power_imaginary).scale(scale[l][m]);
                }
            }
            let next = ((z * current).scale(Interval::ratio((2 * l + 1) as i128, 1))
                - previous.scale(Interval::ratio((l + m) as i128, 1)))
            .scale(Interval::ratio(1, (l - m + 1) as i128));
            previous = current;
            current = next;
        }
        (power_real, power_imaginary) = (
            power_real * x - power_imaginary * y,
            power_real * y + power_imaginary * x,
        );
    }
    values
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
    (0..N)
        .map(|i| {
            (0..N)
                .map(|j| {
                    let identity = if i == j {
                        Interval::ONE
                    } else {
                        Interval::ZERO
                    };
                    let product =
                        (0..K).fold(Interval::ZERO, |sum, k| sum + left[i][k] * right[k][j]);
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
    let heights = centers.map(|z| z.widened(10_000));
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
    let box_radius = 500_000;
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
    let root_error: i128 = 12_000_000;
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

fn read_data(
    input: &str,
) -> (
    [Chart; ADDED],
    [[Interval; MOMENTS]; PARAMETERS],
    [[Interval; DEGREE + 1]; DEGREE + 1],
) {
    let mut numbers = input.split_whitespace();
    let mut next = || Interval::decimal(numbers.next().unwrap());
    let centers = std::array::from_fn(|_| {
        let sign = next();
        assert!((sign.lower == -SCALE || sign.lower == SCALE) && sign.lower == sign.upper);
        Chart {
            sign,
            coordinates: [next(), next()],
        }
    });
    let right_inverse = std::array::from_fn(|_| std::array::from_fn(|_| next()));
    let mut scales = [[Interval::ZERO; DEGREE + 1]; DEGREE + 1];
    for (l, row) in scales.iter_mut().enumerate().skip(1) {
        for (m, entry) in row.iter_mut().enumerate().take(l + 1) {
            let layer = next();
            let order = next();
            assert!(layer.contains(Interval::ratio(l as i128, 1)));
            assert!(order.contains(Interval::ratio(m as i128, 1)));
            *entry = next();
            assert!(entry.lower > 0);
        }
    }
    assert!(numbers.next().is_none());
    (centers, right_inverse, scales)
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
    let path = std::env::args()
        .nth(1)
        .expect("usage: verify-prefix extension-candidate.txt");
    let input = std::fs::read_to_string(path).unwrap();
    let (centers, right_inverse, scales) = read_data(&input);
    let old = inherited_points();
    assert_eq!(old.len(), 25);
    let mut at_center = [Interval::ZERO; MOMENTS];
    for point in &old {
        for (i, x) in moments(point.map(Dual::constant), &scales)
            .into_iter()
            .enumerate()
        {
            at_center[i] = at_center[i] + x.value;
        }
    }
    for chart in centers {
        for (i, x) in moments(chart.cartesian(), &scales).into_iter().enumerate() {
            at_center[i] = at_center[i] + x.value;
        }
    }
    let center_bound = at_center.iter().map(|x| x.absolute()).max().unwrap();
    let radius = SCALE / 1_000_000;
    let mut derivative = [[Interval::ZERO; PARAMETERS]; MOMENTS];
    let mut positions = old;
    let first_level = [positions[3], positions[4], positions[6], positions[8]];
    let first_bound = minimum_squared_separation(&first_level);
    let second_bound = minimum_squared_separation(&positions[..9]);
    let third_bound = minimum_squared_separation(&positions);
    for (i, center) in centers.iter().enumerate() {
        let mut chart = *center;
        for coordinate in 0..2 {
            let width: i128 = right_inverse[2 * i + coordinate]
                .iter()
                .map(|x| x.absolute())
                .sum();
            chart.coordinates[coordinate] =
                chart.coordinates[coordinate].widened(ceil_div(radius * width, SCALE));
        }
        let position = chart.cartesian();
        positions.push(position.map(|x| x.value));
        for (row, moment) in moments(position, &scales).into_iter().enumerate() {
            derivative[row][2 * i] = moment.gradient[0];
            derivative[row][2 * i + 1] = moment.gradient[1];
        }
    }
    let derivative_bound = matrix_residual(&derivative, &right_inverse);
    assert!(derivative_bound < SCALE);
    assert!(center_bound + ceil_div(derivative_bound * radius, SCALE) < radius);
    assert_eq!(positions.len(), 81);
    let fourth_bound = minimum_squared_separation(&positions);
    println!(
        "extension: residual <= {center_bound}/{SCALE}, Lipschitz <= {derivative_bound}/{SCALE}"
    );
    println!("box radius = {radius}/{SCALE}");
    for (count, bound) in [
        (4, first_bound),
        (9, second_bound),
        (25, third_bound),
        (81, fourth_bound),
    ] {
        assert!(25 * count * bound >= 49 * SCALE);
        println!("{count} points: squared separation >= {bound}/{SCALE}");
    }
}
