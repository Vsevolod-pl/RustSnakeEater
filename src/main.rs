use std::usize;

use macroquad::prelude::*;

const SZ: usize = 32;
const FOODTIME: u8 = 64;
const TICKRATE: f64 = 0.1;

#[derive(Clone, Copy)]
enum Cell {
    Empty,
    Head,
    Tail(u16),
    Food(u8),
}

#[derive(Clone, Copy)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

fn check_head_approach(
    field: &[[Cell; SZ]; SZ],
    x: usize,
    y: usize,
    snakedirection: Direction,
) -> bool {
    match snakedirection {
        Direction::Left => return matches!(field[x.saturating_add(SZ.saturating_sub(1))%SZ][y], Cell::Head),
        Direction::Right => return matches!(field[x.saturating_add(1)%SZ][y], Cell::Head),
        Direction::Up => return matches!(field[x][y.saturating_add(SZ.saturating_sub(1))%SZ], Cell::Head),
        Direction::Down => return matches!(field[x][y.saturating_add(1)%SZ], Cell::Head),
    };
}

#[macroquad::main("Snake")]
async fn main() {
    let mut field2 = [[Cell::Empty; SZ]; SZ];
    let mut snakedirection = Direction::Up;

    let game_size = screen_width().min(screen_height());
    let offset_x = (screen_width() - game_size) / 2. + 10.;
    let offset_y = (screen_height() - game_size) / 2. + 10.;
    let sq_size = (screen_height() - offset_y * 2.) / SZ as f32;
    let mut lastupdate: f64 = 0.0;

    let mut field = [[Cell::Empty; SZ]; SZ];
    field[16][16] = Cell::Head;
    let mut snakesize = 0;
    let mut gameover = false;
    let mut needfood = true;

    loop {
        if is_key_down(KeyCode::Right) {
            snakedirection = Direction::Right;
        } else if is_key_down(KeyCode::Left) {
            snakedirection = Direction::Left;
        } else if is_key_down(KeyCode::Up) {
            snakedirection = Direction::Up;
        } else if is_key_down(KeyCode::Down) {
            snakedirection = Direction::Down;
        } else if is_key_down(KeyCode::Enter) {
            field = [[Cell::Empty; SZ]; SZ];
            field[16][16] = Cell::Head;
            snakesize = 0;
            gameover = false;
            needfood = true;
        }

        if get_time() - lastupdate > TICKRATE {
            lastupdate = get_time();
            for (x, row) in field.iter().enumerate() {
                for (y, cell) in row.iter().enumerate() {
                    match cell {
                        Cell::Empty => {
                            if check_head_approach(&field, x, y, snakedirection) {
                                field2[x][y] = Cell::Head;
                            } else {
                                field2[x][y] = Cell::Empty;
                            }
                        }
                        Cell::Head => field2[x][y] = Cell::Tail(snakesize),
                        Cell::Tail(lifetime) => {
                            if check_head_approach(&field, x, y, snakedirection) {
                                gameover = true;
                            }
                            if *lifetime > 0 {
                                field2[x][y] = Cell::Tail(*lifetime-1);
                            } else {
                                field2[x][y] = Cell::Empty;
                            }
                            
                        },
                        Cell::Food(lifetime) => {
                            if check_head_approach(&field, x, y, snakedirection) {
                                snakesize = snakesize.saturating_add(1);
                                needfood = true;
                                field2[x][y] = Cell::Head;
                            } else if *lifetime > 0 {
                                field2[x][y] = Cell::Food(*lifetime-1);
                            } else {
                                field2[x][y] = Cell::Empty;
                                needfood = true;
                            }
                        },
                    }
                }
            }
            if needfood {
                needfood = false;
                let mut new_food = false;
                while !new_food {
                    let newx = rand::gen_range(0, SZ);
                    let newy = rand::gen_range(0, SZ);
                    match field[newx][newy] {
                        Cell::Empty=>{
                            new_food = true;
                            field2[newx][newy] = Cell::Food(FOODTIME);
                        }
                        Cell::Head => {},
                        Cell::Tail(_) => {},
                        Cell::Food(_) => {},
                    }
                }
            }

            field = field2;
        }

        if gameover {
            field = [[Cell::Empty; SZ]; SZ];
        }

        for (x, row) in field.iter().enumerate() {
            for (y, cell) in row.iter().enumerate() {
                let color = match cell {
                    Cell::Empty => BLACK,
                    Cell::Head => RED,
                    Cell::Tail(_) => BROWN,
                    Cell::Food(_) => GOLD,
                };
                draw_rectangle(offset_x+(SZ.saturating_sub(x) as f32)*sq_size, offset_y+(SZ.saturating_sub(y) as f32)*sq_size, sq_size, sq_size, color);
            }
        }
        draw_text(format!("SCORE: {snakesize}").as_str(), 10., 20., 24., LIGHTGRAY);
        if gameover {
            let text = "Game Over. Press [enter] to play again.";
            let font_size = 32.;
            let text_size = measure_text(text, None, font_size as _, 1.0);

            draw_text(
                text,
                screen_width() / 2. - text_size.width / 2.,
                screen_height() / 2. + text_size.height / 2.,
                font_size,
                YELLOW,
            );
        }
        
        next_frame().await;
    }
}
