use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    mem::swap,
};

use rayon::iter::{IntoParallelIterator, ParallelBridge, ParallelIterator};

fn main() {
    let input = std::fs::read_to_string("in.txt").unwrap();
    // let input = std::fs::read_to_string("example.txt").unwrap();

    let mut corners = input
        .lines()
        .map(|l| {
            let (x, y) = l.split_once(",").unwrap();
            (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())
        })
        .collect::<Vec<_>>();

    let mut coords = BTreeSet::new();
    let mut border = BTreeSet::new();
    let mut lines = Vec::new();
    let mut current_point = corners[0];
    for c in &corners[1..] {
        lines.push([current_point, c.clone()]);
        current_point = c.clone();
        coords.insert(c.0);
        coords.insert(c.1);
        border.extend((current_point.0..=c.0).zip(current_point.1..=c.1));
    }
    lines.push([current_point, corners[0]]);

    let mut compress = HashMap::new();
    let mut decompress = HashMap::new();

    // println!("{coords:?}");

    for (i, &c) in coords.iter().enumerate() {
        decompress.insert(2 * i as i64, c);
        compress.insert(c, 2 * i as i64);
    }
    // for line in lines.iter_mut() {
    //     line[0].0 = compress[&line[0].0];
    //     line[1].0 = compress[&line[1].0];
    //     line[0].1 = compress[&line[0].1];
    //     line[1].1 = compress[&line[1].1];
    // }

    // for corner in corners.iter_mut() {
    //     corner.0 = compress[&corner.0];
    //     corner.1 = compress[&corner.1];
    // }

    let mut memo = BTreeMap::new();

    let mut res1 = 0;
    let mut res2 = 0;
    for (i, &(x1, y1)) in corners.iter().enumerate() {
        for &(x2, y2) in corners.iter().skip(i) {
            // let area = (decompress[&y2].abs_diff(decompress[&y1]) + 1)
            //     * (decompress[&x2].abs_diff(decompress[&x1]) + 1);
            let area = (y2.abs_diff(y1) + 1) * (x2.abs_diff(x1) + 1);

            // println!("({x1},{y1}) ({x2},{y2}) {area}");
            if area > res1 {
                res1 = area;
            }
            if area > res2 {
                println!("trying {area}");
                let xrange = if x1 > x2 { x2 + 1..x1 } else { x1 + 1..x2 };
                let yrange = if y1 > y2 { y2 + 1..y1 } else { y1 + 1..y2 };

                let c3 = (x1, y2);
                let c4 = (x2, y1);

                if !is_point_inside(c3, &lines, &mut memo)
                    || !is_point_inside(c4, &lines, &mut memo)
                {
                    continue;
                }

                let iter = xrange
                    .clone()
                    .flat_map(|x| [(x, yrange.start), (x, yrange.end)])
                    .chain(
                        yrange
                            .clone()
                            .flat_map(|y| [(xrange.start, y), (xrange.end, y)]),
                    );
                let iter = xrange
                    .flat_map(|x| yrange.clone().map(move |y| (x, y)))
                    .par_bridge();

                let valid = !iter.any(|p| border.contains(&p));

                if valid {
                    println!("found {area}");
                    res2 = area;
                }
            }
        }
    }

    println!("{res1}");
    println!("{res2}");
}

// fn intersects(
//     [(mut ax1, mut ay1), (mut ax2, mut ay2)]: [(i64, i64); 2],
//     [(mut bx1, mut by1), (mut bx2, mut by2)]: [(i64, i64); 2],
// ) -> bool {
//     if ay1 == ay2 {
//         if ax2 > ax1 {
//             swap(&mut ax1, &mut ax2);
//         }
//
//     }
//     false
// }

fn is_point_inside(
    point: (i64, i64),
    lines: &[[(i64, i64); 2]],
    memo: &mut BTreeMap<(i64, i64), bool>,
) -> bool {
    if let Some(res) = memo.get(&point).cloned() {
        return res;
    }

    let mut crosses = 0;
    for line in lines {
        if line[0] == point || line[1] == point {
            memo.insert(point, true);
            return true;
        }

        let xrange = if line[0].0 < line[1].0 {
            line[0].0..line[1].0 + 1
        } else {
            line[1].0..line[0].0 + 1
        };
        let yrange = if line[0].1 < line[1].1 {
            line[0].1..line[1].1 + 1
        } else {
            line[1].1..line[0].1 + 1
        };

        if xrange.contains(&point.0) && yrange.contains(&point.1) {
            memo.insert(point, true);
            return true;
        }

        let is_horizontal = line[0].1 == line[1].1;

        if is_horizontal && (0..point.1).contains(&line[0].1) && xrange.contains(&point.0) {
            // println!("{line:?}");
            // println!("line crossed");
            crosses += 1
        }
    }

    // println!("crosses={crosses}");

    let res = (crosses % 2) == 1;
    memo.insert(point, res);
    res
}
