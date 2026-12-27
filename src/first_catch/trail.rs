//! Local click paths, priced by height change and tree clearance. A moving
//! butterfly click always resolves to the same fern, even mid-flight.
use super::{Take, trunks};
use bevy::prelude::*;
use std::collections::{BinaryHeap, VecDeque};

const STEP: f32 = 0.20;
const N: usize = 151;
const HALF: f32 = 15.;
fn cell(p: Vec2) -> usize {
    let v = ((p + Vec2::splat(HALF)) / STEP)
        .round()
        .clamp(Vec2::ZERO, Vec2::splat(N as f32 - 1.));
    v.y as usize * N + v.x as usize
}
fn point(i: usize) -> Vec2 {
    Vec2::new((i % N) as f32, (i / N) as f32) * STEP - Vec2::splat(HALF)
}
pub fn free(p: Vec2, visitors: bool) -> bool {
    if p.abs().max_element() > HALF {
        return false;
    }
    if ((p - Vec2::new(12.4, -5.75)) / Vec2::new(3.15, 3.97)).length_squared() < 1. {
        return false;
    }
    if visitors
        && (p.distance_squared(Vec2::new(4.71, -6.08)) < 0.20
            || p.distance_squared(Vec2::new(4.80, -5.47)) < 0.20)
    {
        return false;
    }
    trunks()
        .iter()
        .all(|&(x, z, r)| p.distance_squared(Vec2::new(x, z)) > (r * 1.17 + 0.265).powi(2))
}
fn direct(a: Vec2, b: Vec2, visitors: bool) -> bool {
    let n = (a.distance(b) / 0.088).ceil() as i32;
    (1..=n).all(|k| free(a.lerp(b, k as f32 / n as f32), visitors))
}
pub fn route(land: &Take, from: Vec2, to: Vec2, visitors: bool) -> VecDeque<Vec2> {
    if from.distance(to) < 0.56 && direct(from, to, visitors) {
        return VecDeque::from([to]);
    }
    let mut cost = vec![f32::INFINITY; N * N];
    let mut prev = vec![usize::MAX; N * N];
    let mut queue = BinaryHeap::new();
    let start = cell(from);
    let end = cell(to);
    let mut nearest = start;
    cost[start] = 0.;
    queue.push((0i32, start));
    let mut visited = vec![false; N * N];
    while let Some((_, i)) = queue.pop() {
        if visited[i] {
            continue;
        }
        visited[i] = true;
        let here = point(i);
        if here.distance_squared(to) < point(nearest).distance_squared(to) {
            nearest = i;
        }
        if i == end || here.distance_squared(to) < 0.023 {
            break;
        }
        let level = land.ground(here);
        for z in -1..=1isize {
            for x in -1..=1isize {
                let Some(j) = i.checked_add_signed(z * N as isize + x) else {
                    continue;
                };
                if j >= N * N || visited[j] {
                    continue;
                }
                let next = point(j);
                if next.distance_squared(here) > 0.09
                    || !free(next, visitors)
                    || !free(here.lerp(next, 0.5), visitors)
                {
                    continue;
                }
                let c = cost[i] + here.distance(next) + (land.ground(next) - level).abs() * 2.4;
                if c >= cost[j] {
                    continue;
                }
                cost[j] = c;
                prev[j] = i;
                queue.push((-((c + next.distance(to)) * 10000.) as i32, j));
            }
        }
    }
    let mut path = vec![];
    let mut i = nearest;
    if point(i).distance(to) < 0.31 && direct(point(i), to, visitors) {
        path.push(to)
    }
    while i != start && prev[i] != usize::MAX {
        path.push(point(i));
        i = prev[i];
    }
    let mut result = VecDeque::new();
    let mut last = from;
    while let Some(mut at) = path.pop() {
        while let Some(&test) = path.last() {
            if test.distance(last) > 0.86 || !direct(last, test, visitors) {
                break;
            }
            at = path.pop().unwrap();
        }
        if at.distance(last) > 0.005 {
            result.push_back(at);
            last = at;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_lanes_are_walkable() {
        let take = Take::load().unwrap();
        let a = Vec2::new(3.597, -5.74);
        let b = Vec2::new(0.351, -4.008);
        for (start, end) in [(Vec2::ZERO, a), (a, b), (b, a)] {
            let mut last = start;
            for next in route(&take, start, end, true) {
                assert!(direct(last, next, true), "{last} to {next}");
                last = next;
            }
            assert!(last.distance(end) < 0.02, "Reached {last} expected {end}");
        }
    }
}
