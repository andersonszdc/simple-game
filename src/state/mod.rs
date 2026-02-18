//! State contains all the game state and logic.

use bracket_lib::prelude::*;

const GAME_WINDOW_HEIGHT: isize = 50;
const GAME_WINDOW_WIDTH: isize = 80;
const BOX_HEIGHT: isize = 5;
const BOX_WIDTH: isize = 5;
const CEILING_POS: isize = 5;
const FLOOR_POS: isize = 45;
const CEILING_COLLISION: isize = CEILING_POS + 1;
const FLOOR_COLLISION: isize = FLOOR_POS - BOX_HEIGHT - 1;

enum Moving {
    Not,
    Up,
    Down,
}

pub struct State {
    box_y: isize,
    box_moving: Moving,
}

pub fn new() -> State {
    return State {
        box_y: FLOOR_COLLISION,
        box_moving: Moving::Not,
    }
}

impl GameState for State {
    fn tick(&mut self, bterm: &mut BTerm) {
        self.keyboard_input(bterm);
        self.render(bterm);
    }
}

impl State {
    fn keyboard_input(&mut self, bterm: &mut BTerm) {
        match bterm.key {
            None => {}
            Some(VirtualKeyCode::Space) => {
                if self.box_y == FLOOR_COLLISION {
                    self.box_moving = Moving::Up;
                }
            }
            _ => {}
        };
    }

    fn render(&mut self, bterm: &mut BTerm) {
        bterm.cls_bg(WHITE);
        bterm.draw_bar_horizontal(
            0,
            CEILING_POS,
            GAME_WINDOW_WIDTH,
            GAME_WINDOW_HEIGHT,
            GAME_WINDOW_HEIGHT,
            YELLOW,
            YELLOW,
        );

        bterm.draw_bar_horizontal(
            0,
            FLOOR_POS,
            GAME_WINDOW_WIDTH,
            GAME_WINDOW_HEIGHT,
            GAME_WINDOW_HEIGHT,
            YELLOW,
            YELLOW,
        );

        bterm.draw_box_double(
            (GAME_WINDOW_WIDTH/2)-3,
            self.box_y,
            BOX_WIDTH,
            BOX_WIDTH,
            RED,
            RED,
        );

        match self.box_moving {
            Moving::Down => {
                self.box_y += 1;
                if self.box_y == FLOOR_COLLISION {
                    self.box_moving = Moving::Not;
                }
            }

            Moving::Up => {
                self.box_y -= 1;
                if self.box_y == CEILING_COLLISION {
                    self.box_moving = Moving::Down;
                }
            }

            Moving::Not => {}
        }
    }
}
