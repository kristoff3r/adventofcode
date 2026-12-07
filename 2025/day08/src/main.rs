use glam::I64Vec3;
use partitions::PartitionVec;

fn main() {
    let input = std::fs::read_to_string("in.txt").unwrap();
    const COUNT: usize = 1000;
    // let input = std::fs::read_to_string("example.txt").unwrap();
    // const COUNT: usize = 10;

    let coords = input
        .lines()
        .map(|l| {
            I64Vec3::from_slice(
                &l.split(",")
                    .map(|v| v.parse::<i64>().unwrap())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<I64Vec3>>();

    let mut connections = Vec::new();
    for (i, coord1) in coords.iter().enumerate() {
        for (j, coord2) in coords.iter().enumerate().skip(i + 1) {
            let dist = coord1.distance_squared(*coord2);
            connections.push((dist, i, j));
        }
    }

    connections.sort_unstable_by_key(|k| k.0);

    let mut partitions: PartitionVec<I64Vec3> = PartitionVec::from_iter(&coords);

    for &(_dist, i, j) in connections.iter().take(COUNT) {
        // println!("{} <-> {} {}", coords[i], coords[j], _dist.isqrt());
        partitions.union(i, j);
    }

    let mut sets = partitions
        .all_sets()
        .map(|set| set.count())
        .collect::<Vec<_>>();
    sets.sort();

    let res1 = sets.iter().rev().take(3).product::<usize>();

    println!("{res1}");

    let mut res2 = 0;
    for &(_dist, i, j) in connections.iter().skip(COUNT) {
        partitions.union(i, j);
        if partitions.amount_of_sets() == 1 {
            res2 = coords[i].x * coords[j].x;
            break;
        }
    }
    println!("{res2}");
}
