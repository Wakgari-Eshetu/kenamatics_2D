use crate::maths::Point2;

pub const GRID_W: usize = 40;
pub const GRID_H: usize = 12;

pub fn draw_frame(pos: Point2, max_x: f64, max_y: f64) {
    let mut grid = [['.'; GRID_W]; GRID_H];

    if pos.x >= 0.0 && pos.x <= max_x && pos.y >= 0.0 && pos.y <= max_y {
        let col = ((pos.x / max_x) * ((GRID_W - 1) as f64)) as usize;
        let norm_y = pos.y / max_y;
        let row_from_bottom = (norm_y * ((GRID_H - 1) as f64)) as usize;
        let row = (GRID_H - 1) - row_from_bottom;
        grid[row][col] = 'o';
    }

    for row in grid {
        for ch in row {
            print!("{}", ch);
        }
        println!();
    }
    println!("{}", "-".repeat(GRID_W));
}