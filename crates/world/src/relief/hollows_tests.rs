use super::*;

#[test]
fn a_hollow_keeps_a_quarter_of_its_depth_and_its_outline() {
    // Face 0 is the sea. On another face, a hollow of two cells, 400 m and
    // 800 m under a rim cell at 100 m, on a plateau at 300 m; the rest
    // drains.
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let mut h = vec![300.0_f32; n];
    let mut sea = vec![0_u8; n];
    h[..n / 6].fill(-50.0);
    sea[..n / 6].fill(1);
    // The rim cell is the lowest way out of the hollow: a channel of
    // cells at its height joins it to the sea.
    let (upper, lower) = (grid.cell(5, 4, 4), grid.cell(5, 5, 4));
    let mut channel = vec![upper];
    let mut from = vec![usize::MAX; n];
    from[upper] = upper;
    let end = 'search: {
        let mut i = 0;
        while i < channel.len() {
            for j in grid.neighbours(channel[i]) {
                if from[j] == usize::MAX && j != lower {
                    from[j] = channel[i];
                    if sea[j] == 1 {
                        break 'search j;
                    }
                    channel.push(j);
                }
            }
            i += 1;
        }
        panic!("the sea is reached")
    };
    let mut k = from[end];
    while k != upper {
        h[k] = 100.0;
        k = from[k];
    }
    h[upper] = -300.0;
    h[lower] = -700.0;
    let before = h.clone();
    shallow(&grid, &mut h, &sea);
    assert_eq!((h[upper], h[lower]), (0.0, -100.0));
    for k in (0..n).filter(|&k| k != upper && k != lower) {
        assert_eq!(h[k], before[k], "cell {k}");
    }
}
