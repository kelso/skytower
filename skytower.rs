use macroquad::audio::{PlaySoundParams, Sound, load_sound, play_sound, play_sound_once};
use macroquad::prelude::*;

#[derive(Clone)]
struct Sounds {
    jump: Sound,
    megajump: Sound,
    gameover: Sound,
}

const SCREEN_W: f32 = 480.0;
const SCREEN_H: f32 = 720.0;

const PLAYER_W: f32 = 32.0;
const PLAYER_H: f32 = 32.0;
const MOVE_SPEED: f32 = 260.0;
const JUMP_VEL: f32 = -520.0;
const GRAVITY: f32 = 1400.0;

const PLATFORM_W: f32 = 80.0;
const PLATFORM_H: f32 = 14.0;

const MIN_V_GAP: f32 = 55.0;
const MAX_V_GAP: f32 = 85.0;
const MAX_H_GAP: f32 = 140.0;

const SCROLL_SPEED: f32 = 80.0;
const SCROLL_ACCEL: f32 = 2.0;

const JUMP_COMBO_BONUS: f32 = 0.35;
const JUMP_COMBO_MAX: i32 = 3;

struct Player {
    pos: Vec2,
    vel: Vec2,
    on_ground: bool,
}

struct Platform {
    pos: Vec2,
}

struct Game {
    player: Player,
    platforms: Vec<Platform>,
    scroll_y: f32,
    scroll_speed: f32,
    highest_platform_y: f32,
    highest_platform_x: f32,
    game_over: bool,
    score: i32,
    sounds: Sounds,
    jump_combo: i32,
    last_jump_dir: i32,
    space_held_continuously: bool,
}

impl Game {
    fn new(sounds: Sounds) -> Self {
        let start_x = SCREEN_W / 2.0 - PLATFORM_W / 2.0;
        let mut platforms = vec![Platform {
            pos: vec2(start_x, SCREEN_H - 100.0),
        }];

        let mut last_x = start_x;
        let mut y = SCREEN_H - 100.0;
        while y > -400.0 {
            y -= rand::gen_range(MIN_V_GAP, MAX_V_GAP);
            let (min_x, max_x) = reachable_x_range(last_x);
            let x = rand::gen_range(min_x, max_x);
            platforms.push(Platform { pos: vec2(x, y) });
            last_x = x;
        }

        let (highest_y, highest_x) = platforms
            .iter()
            .min_by(|a, b| a.pos.y.partial_cmp(&b.pos.y).unwrap())
            .map(|p| (p.pos.y, p.pos.x))
            .unwrap();

        Self {
            player: Player {
                pos: vec2(SCREEN_W / 2.0 - PLAYER_W / 2.0, SCREEN_H - 140.0),
                vel: vec2(0.0, 0.0),
                on_ground: false,
            },
            platforms,
            scroll_y: 0.0,
            scroll_speed: SCROLL_SPEED,
            highest_platform_y: highest_y,
            highest_platform_x: highest_x,
            game_over: false,
            score: 0,
            sounds,
            jump_combo: 0,
            last_jump_dir: 0,
            space_held_continuously: false,
        }
    }

    fn update(&mut self, dt: f32) {
        if self.game_over {
            if is_key_pressed(KeyCode::R) {
                *self = Game::new(self.sounds.clone());
            }
            return;
        }

        let dir = if is_key_down(KeyCode::Left) {
            -1
        } else if is_key_down(KeyCode::Right) {
            1
        } else {
            0
        };

        self.player.vel.x = dir as f32 * MOVE_SPEED;

        if !is_key_down(KeyCode::Space) {
            self.space_held_continuously = false;
        }

        if is_key_down(KeyCode::Space) && self.player.on_ground {
            let combo_active =
                self.space_held_continuously && dir != 0 && dir == self.last_jump_dir;
            self.jump_combo = if combo_active {
                (self.jump_combo + 1).min(JUMP_COMBO_MAX)
            } else {
                0
            };
            let multiplier = 1.0 + JUMP_COMBO_BONUS * self.jump_combo as f32;
            self.player.vel.y = JUMP_VEL * multiplier;
            self.player.on_ground = false;
            self.last_jump_dir = dir;
            self.space_held_continuously = true;
            if self.jump_combo > 0 {
                play_sound_once(&self.sounds.megajump);
            } else {
                play_sound_once(&self.sounds.jump);
            }
        }

        self.player.vel.y += GRAVITY * dt;
        let prev_y = self.player.pos.y;
        self.player.pos.x += self.player.vel.x * dt;
        self.player.pos.y += self.player.vel.y * dt;

        if self.player.pos.x < 0.0 {
            self.player.pos.x = 0.0;
        }
        if self.player.pos.x + PLAYER_W > SCREEN_W {
            self.player.pos.x = SCREEN_W - PLAYER_W;
        }

        self.player.on_ground = false;
        if self.player.vel.y > 0.0 {
            let prev_bottom = prev_y + PLAYER_H;
            let curr_bottom = self.player.pos.y + PLAYER_H;
            for plat in &self.platforms {
                let top = plat.pos.y;
                let left = plat.pos.x;
                let right = plat.pos.x + PLATFORM_W;
                let p_right = self.player.pos.x + PLAYER_W;
                if p_right > left
                    && self.player.pos.x < right
                    && prev_bottom <= top
                    && curr_bottom >= top
                {
                    self.player.pos.y = top - PLAYER_H;
                    self.player.vel.y = 0.0;
                    self.player.on_ground = true;
                    break;
                }
            }
        }

        self.scroll_speed += SCROLL_ACCEL * dt;
        self.scroll_y -= self.scroll_speed * dt;

        let screen_bottom_world = self.scroll_y + SCREEN_H;
        if self.player.pos.y >= screen_bottom_world {
            self.game_over = true;
            play_sound_once(&self.sounds.gameover);
        }

        self.platforms.retain(|p| p.pos.y < self.scroll_y + SCREEN_H + 50.0);

        while self.highest_platform_y > self.scroll_y - 200.0 {
            let new_y = self.highest_platform_y - rand::gen_range(MIN_V_GAP, MAX_V_GAP);
            let (min_x, max_x) = reachable_x_range(self.highest_platform_x);
            let new_x = rand::gen_range(min_x, max_x);
            self.platforms.push(Platform { pos: vec2(new_x, new_y) });
            self.highest_platform_y = new_y;
            self.highest_platform_x = new_x;
        }

        self.score = (-self.scroll_y) as i32;
    }

    fn draw(&self) {
        clear_background(Color::from_rgba(30, 30, 50, 255));

        for plat in &self.platforms {
            let screen_y = plat.pos.y - self.scroll_y;
            if screen_y > -PLATFORM_H && screen_y < SCREEN_H {
                draw_rectangle(plat.pos.x, screen_y, PLATFORM_W, PLATFORM_H, GREEN);
            }
        }

        let player_screen_y = self.player.pos.y - self.scroll_y;
        draw_rectangle(self.player.pos.x, player_screen_y, PLAYER_W, PLAYER_H, YELLOW);

        draw_text(&format!("Skóre: {}", self.score), 10.0, 24.0, 28.0, WHITE);

        if self.game_over {
            let text = "GAME OVER";
            let size = measure_text(text, None, 48, 1.0);
            draw_text(
                text,
                SCREEN_W / 2.0 - size.width / 2.0,
                SCREEN_H / 2.0,
                48.0,
                RED,
            );
            let hint = "Stlac R pre restart";
            let hsize = measure_text(hint, None, 24, 1.0);
            draw_text(
                hint,
                SCREEN_W / 2.0 - hsize.width / 2.0,
                SCREEN_H / 2.0 + 40.0,
                24.0,
                WHITE,
            );
        }
    }
}

fn reachable_x_range(prev_x: f32) -> (f32, f32) {
    let min_x = (prev_x - MAX_H_GAP).max(0.0);
    let max_x = (prev_x + MAX_H_GAP).min(SCREEN_W - PLATFORM_W);
    (min_x, max_x)
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Skytower".to_owned(),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let sounds = Sounds {
        jump: load_sound("assets/jump.wav").await.unwrap(),
        megajump: load_sound("assets/megajump.wav").await.unwrap(),
        gameover: load_sound("assets/gameover.wav").await.unwrap(),
    };
    let music = load_sound("assets/music.wav").await.unwrap();
    play_sound(
        &music,
        PlaySoundParams {
            looped: true,
            volume: 0.35,
        },
    );
    let mut game = Game::new(sounds);
    loop {
        let dt = get_frame_time();
        game.update(dt);
        game.draw();
        next_frame().await;
    }
}
