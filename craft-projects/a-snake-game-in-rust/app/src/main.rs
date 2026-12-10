//! Snake — a classic grid snake game built with macroquad.
//! All tuning numbers live in MECHANICS.md / mechanics.json and the constants below.

use macroquad::prelude::*;
use std::collections::VecDeque;

// ---- Mechanics (keep in sync with MECHANICS.md and mechanics.json) ----
const GRID_W: i32 = 24;
const GRID_H: i32 = 18;
const CELL: f32 = 30.0;
const HUD_H: f32 = 48.0;
const START_LEN: usize = 3;
const START_SPEED: f32 = 8.0; // moves per second
const SPEED_STEP: f32 = 0.25; // extra moves per second per food eaten
const MAX_SPEED: f32 = 20.0;
const FOOD_POINTS: u32 = 10;
const GROW_PER_FOOD: u32 = 1;
const TURN_BUFFER: usize = 2;

const WIN_W: f32 = GRID_W as f32 * CELL;
const WIN_H: f32 = GRID_H as f32 * CELL + HUD_H;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Title,
    Playing,
    Paused,
    GameOver,
}

struct Game {
    snake: VecDeque<(i32, i32)>, // front = head
    dir: Dir,
    turns: VecDeque<Dir>,
    food: (i32, i32),
    grow: u32,
    score: u32,
    best: u32,
    eaten: u32,
    timer: f32,
    state: State,
    rng: u64,
    hud_drawn: bool,
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            snake: VecDeque::new(),
            dir: Dir::Right,
            turns: VecDeque::new(),
            food: (0, 0),
            grow: 0,
            score: 0,
            best: 0,
            eaten: 0,
            timer: 0.0,
            state: State::Title,
            rng: seed | 1,
            hud_drawn: false,
        };
        g.reset();
        g.state = State::Title;
        g
    }

    fn reset(&mut self) {
        self.snake.clear();
        let y = GRID_H / 2;
        let x = GRID_W / 4 + START_LEN as i32 - 1;
        for i in 0..START_LEN as i32 {
            self.snake.push_back((x - i, y));
        }
        self.dir = Dir::Right;
        self.turns.clear();
        self.grow = 0;
        self.score = 0;
        self.eaten = 0;
        self.timer = 0.0;
        self.place_food();
        self.state = State::Playing;
    }

    fn rand(&mut self) -> u64 {
        // xorshift64
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn place_food(&mut self) {
        let free = (GRID_W * GRID_H) as usize - self.snake.len();
        if free == 0 {
            return;
        }
        let mut n = (self.rand() % free as u64) as usize;
        for y in 0..GRID_H {
            for x in 0..GRID_W {
                if !self.snake.contains(&(x, y)) {
                    if n == 0 {
                        self.food = (x, y);
                        return;
                    }
                    n -= 1;
                }
            }
        }
    }

    fn speed(&self) -> f32 {
        (START_SPEED + SPEED_STEP * self.eaten as f32).min(MAX_SPEED)
    }

    /// Queue a turn; reversing into yourself and repeats are ignored.
    fn steer(&mut self, d: Dir) {
        let last = *self.turns.back().unwrap_or(&self.dir);
        if d == last || d == last.opposite() || self.turns.len() >= TURN_BUFFER {
            return;
        }
        self.turns.push_back(d);
    }

    fn step(&mut self) {
        if let Some(d) = self.turns.pop_front() {
            self.dir = d;
        }
        let (dx, dy) = self.dir.delta();
        let head = self.snake[0];
        let next = (head.0 + dx, head.1 + dy);
        // Walls kill.
        if next.0 < 0 || next.0 >= GRID_W || next.1 < 0 || next.1 >= GRID_H {
            self.die();
            return;
        }
        // Tail cell frees up this move unless growing.
        let tail_moves = self.grow == 0;
        let hits_body = self
            .snake
            .iter()
            .enumerate()
            .any(|(i, c)| *c == next && !(tail_moves && i == self.snake.len() - 1));
        if hits_body {
            self.die();
            return;
        }
        self.snake.push_front(next);
        if self.grow > 0 {
            self.grow -= 1;
        } else {
            self.snake.pop_back();
        }
        if next == self.food {
            self.score += FOOD_POINTS;
            self.eaten += 1;
            self.grow += GROW_PER_FOOD;
            self.best = self.best.max(self.score);
            self.place_food();
        }
    }

    fn die(&mut self) {
        self.best = self.best.max(self.score);
        self.state = State::GameOver;
    }

    fn update(&mut self, dt: f32) {
        if self.state != State::Playing {
            return;
        }
        self.timer += dt.min(0.25);
        let interval = 1.0 / self.speed();
        while self.timer >= interval && self.state == State::Playing {
            self.timer -= interval;
            self.step();
        }
    }

    fn handle_input(&mut self) {
        let dirs = [
            (KeyCode::Up, Dir::Up),
            (KeyCode::W, Dir::Up),
            (KeyCode::Down, Dir::Down),
            (KeyCode::S, Dir::Down),
            (KeyCode::Left, Dir::Left),
            (KeyCode::A, Dir::Left),
            (KeyCode::Right, Dir::Right),
            (KeyCode::D, Dir::Right),
        ];
        let start = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);
        match self.state {
            State::Title | State::GameOver => {
                if start {
                    self.reset();
                }
            }
            State::Playing => {
                for (k, d) in dirs {
                    if is_key_pressed(k) {
                        self.steer(d);
                    }
                }
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Space) {
                    self.state = State::Paused;
                }
            }
            State::Paused => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) || start {
                    self.state = State::Playing;
                }
            }
        }
    }

    // ---- Drawing ----
    fn draw(&mut self) {
        clear_background(Color::from_rgba(18, 22, 30, 255));
        // Board with checker pattern.
        for y in 0..GRID_H {
            for x in 0..GRID_W {
                let c = if (x + y) % 2 == 0 {
                    Color::from_rgba(38, 52, 40, 255)
                } else {
                    Color::from_rgba(44, 60, 46, 255)
                };
                draw_rectangle(x as f32 * CELL, HUD_H + y as f32 * CELL, CELL, CELL, c);
            }
        }
        // Food: a red apple with a leaf.
        let (fx, fy) = self.cell_center(self.food);
        let pulse = 1.0 + 0.06 * (get_time() as f32 * 6.0).sin();
        draw_circle(fx, fy + 1.0, CELL * 0.36 * pulse, Color::from_rgba(220, 50, 55, 255));
        draw_circle(fx - 4.0, fy - 3.0, CELL * 0.1, Color::from_rgba(255, 140, 140, 255));
        draw_line(fx, fy - CELL * 0.3, fx + 3.0, fy - CELL * 0.45, 2.0, Color::from_rgba(110, 70, 30, 255));
        draw_circle(fx + 6.0, fy - CELL * 0.38, 3.5, Color::from_rgba(90, 190, 80, 255));
        // Snake body, tail to head.
        let n = self.snake.len();
        for (i, &c) in self.snake.iter().enumerate().rev() {
            let t = i as f32 / n.max(1) as f32;
            let col = Color::new(0.35 - 0.15 * t, 0.85 - 0.3 * t, 0.35 - 0.1 * t, 1.0);
            let pad = 2.0;
            draw_rectangle(
                c.0 as f32 * CELL + pad,
                HUD_H + c.1 as f32 * CELL + pad,
                CELL - pad * 2.0,
                CELL - pad * 2.0,
                col,
            );
            // Fill gap toward previous segment so the body looks continuous.
            if i + 1 < n {
                let p = self.snake[i + 1];
                let (ax, ay) = self.cell_center(c);
                let (bx, by) = self.cell_center(p);
                let w = CELL - pad * 2.0;
                draw_rectangle(ax.min(bx) - w / 2.0, ay.min(by) - w / 2.0, (ax - bx).abs() + w, (ay - by).abs() + w, col);
            }
        }
        // Eyes on the head.
        if let Some(&h) = self.snake.front() {
            let (hx, hy) = self.cell_center(h);
            let (dx, dy) = self.dir.delta();
            let (px, py) = (-dy as f32, dx as f32);
            for s in [-1.0, 1.0] {
                let ex = hx + dx as f32 * 5.0 + px * 6.0 * s;
                let ey = hy + dy as f32 * 5.0 + py * 6.0 * s;
                draw_circle(ex, ey, 4.0, WHITE);
                draw_circle(ex + dx as f32 * 1.5, ey + dy as f32 * 1.5, 2.0, BLACK);
            }
        }
        self.draw_hud();
        self.draw_overlay();
    }

    fn cell_center(&self, c: (i32, i32)) -> (f32, f32) {
        (c.0 as f32 * CELL + CELL / 2.0, HUD_H + c.1 as f32 * CELL + CELL / 2.0)
    }

    fn draw_hud(&mut self) {
        draw_rectangle(0.0, 0.0, WIN_W, HUD_H, Color::from_rgba(12, 14, 20, 255));
        draw_text(&format!("SCORE {}", self.score), 16.0, 32.0, 32.0, WHITE);
        let best = format!("BEST {}", self.best);
        let bw = measure_text(&best, None, 32, 1.0).width;
        draw_text(&best, WIN_W - bw - 16.0, 32.0, 32.0, Color::from_rgba(255, 210, 90, 255));
        let len = format!("LENGTH {}", self.snake.len());
        let lw = measure_text(&len, None, 24, 1.0).width;
        draw_text(&len, (WIN_W - lw) / 2.0, 30.0, 24.0, Color::from_rgba(150, 200, 150, 255));
        self.hud_drawn = true;
    }

    fn draw_overlay(&self) {
        let (title, sub) = match self.state {
            State::Playing => return,
            State::Title => ("SNAKE", "Press ENTER or SPACE to start"),
            State::Paused => ("PAUSED", "Press P to continue"),
            State::GameOver => ("GAME OVER", "Press ENTER or SPACE to play again"),
        };
        draw_rectangle(0.0, HUD_H, WIN_W, WIN_H - HUD_H, Color::new(0.0, 0.0, 0.0, 0.55));
        let cy = HUD_H + (WIN_H - HUD_H) / 2.0;
        let tw = measure_text(title, None, 72, 1.0).width;
        draw_text(title, (WIN_W - tw) / 2.0, cy - 10.0, 72.0, Color::from_rgba(120, 230, 120, 255));
        let sw = measure_text(sub, None, 28, 1.0).width;
        draw_text(sub, (WIN_W - sw) / 2.0, cy + 36.0, 28.0, WHITE);
        if self.state == State::Title {
            let h = "Arrows / WASD to steer   P to pause";
            let hw = measure_text(h, None, 22, 1.0).width;
            draw_text(h, (WIN_W - hw) / 2.0, cy + 72.0, 22.0, Color::from_rgba(180, 180, 180, 255));
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: WIN_W as i32,
        window_height: WIN_H as i32,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    }
}

fn save_screenshot(path: &str) {
    // export_png already writes the screen data the right way up.
    let mut flipped = get_screen_data();
    for px in flipped.bytes.chunks_mut(4) {
        px[3] = 255;
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    flipped.export_png(path);
}

fn arg_value(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

/// Scripted play-through measured from the game's own state.
async fn self_test(path: String) {
    let mut g = Game::new(12345);
    g.reset(); // like pressing Enter on the title screen
    let start_head = g.snake[0];
    let start_len = g.snake.len();
    // Put food two cells ahead so the scripted run eats it.
    g.food = (start_head.0 + 2, start_head.1);

    let dt = 1.0 / 60.0;
    let mut frames = 0;
    let mut turned_ok = false;
    let mut steered = false;
    let mut reverse_ignored = false;
    while frames < 180 {
        if frames == 40 && !steered {
            g.steer(Dir::Down); // scripted key press
            let before = g.turns.len();
            g.steer(Dir::Up); // pressing the opposite way must be ignored
            reverse_ignored = g.turns.len() == before;
            steered = true;
        }
        g.update(dt);
        if steered && g.dir == Dir::Down {
            turned_ok = true;
        }
        g.draw();
        next_frame().await;
        frames += 1;
    }
    let head = g.snake[0];
    let moved = (head.0 - start_head.0).abs() + (head.1 - start_head.1).abs();
    let ate = g.eaten >= 1 && g.score >= FOOD_POINTS && g.snake.len() > start_len;

    // Wall death check on a fresh game: drive right until the wall.
    let mut w = Game::new(7);
    w.reset();
    for _ in 0..(GRID_W * 2) {
        w.step();
        if w.state == State::GameOver {
            break;
        }
    }
    let wall_kills = w.state == State::GameOver;

    let steps = format!(
        "{{\"version\": 1, \"steps\": [\
{{\"step\": \"move\", \"passed\": {}, \"detail\": \"head moved {} cells in 3 s and turned down on command: {}; reverse press ignored: {}\"}}, \
{{\"step\": \"act\", \"passed\": {}, \"detail\": \"ate {} food, score {}, length {} -> {}\"}}, \
{{\"step\": \"hud\", \"passed\": {}, \"detail\": \"score, best and length bar drawn each frame\"}}, \
{{\"step\": \"game over\", \"passed\": {}, \"detail\": \"hitting the wall ends the game\"}}]}}\n",
        moved > 0 && turned_ok,
        moved,
        turned_ok,
        reverse_ignored,
        ate,
        g.eaten,
        g.score,
        start_len,
        g.snake.len(),
        g.hud_drawn,
        wall_kills
    );
    if let Some(dir) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&path, steps).expect("write self-test results");
}

/// On Linux with no display (e.g. an automated check), start a private virtual
/// X server so the --screenshot / --self-test window can still draw. It never
/// takes focus from the person's real desktop.
#[cfg(target_os = "linux")]
fn ensure_display() -> Option<std::process::Child> {
    let has = |k: &str| std::env::var(k).map(|v| !v.is_empty()).unwrap_or(false);
    if has("DISPLAY") || has("WAYLAND_DISPLAY") {
        return None;
    }
    for n in 99..400 {
        if std::path::Path::new(&format!("/tmp/.X{n}-lock")).exists()
            || std::path::Path::new(&format!("/tmp/.X11-unix/X{n}")).exists()
        {
            continue;
        }
        let child = std::process::Command::new("Xvfb")
            .args([&format!(":{n}"), "-screen", "0", "1280x1024x24", "-nolisten", "tcp", "-terminate"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        let Ok(mut child) = child else { return None };
        let sock = format!("/tmp/.X11-unix/X{n}");
        for _ in 0..100 {
            if std::path::Path::new(&sock).exists() {
                // SAFETY: called at startup before any other thread exists.
                unsafe { std::env::set_var("DISPLAY", format!(":{n}")) };
                return Some(child);
            }
            if let Ok(Some(_)) = child.try_wait() {
                break; // display number taken; try the next one
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let _ = child.kill();
    }
    None
}

fn main() {
    let automated = arg_value("--screenshot").is_some() || arg_value("--self-test").is_some();
    #[cfg(target_os = "linux")]
    let mut xvfb = if automated { ensure_display() } else { None };
    #[cfg(not(target_os = "linux"))]
    let _ = automated;
    macroquad::Window::from_config(window_conf(), amain());
    #[cfg(target_os = "linux")]
    if let Some(c) = xvfb.as_mut() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

async fn amain() {
    if let Some(path) = arg_value("--self-test") {
        self_test(path).await;
        return;
    }
    let screenshot = arg_value("--screenshot");
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42);
    let mut g = Game::new(seed);
    if screenshot.is_some() {
        // Show a game in progress for the picture.
        g.reset();
        g.rng = 99;
        g.place_food();
        g.grow = 4;
        g.score = 40;
        g.eaten = 4;
        g.best = 120;
    }
    let mut frames = 0u32;
    loop {
        if screenshot.is_none() {
            g.handle_input();
        } else if frames == 30 {
            g.steer(Dir::Down);
        } else if frames == 50 {
            g.steer(Dir::Right);
        }
        g.update(get_frame_time());
        g.draw();
        frames += 1;
        if let Some(path) = &screenshot {
            if frames >= 120 {
                save_screenshot(path);
                return;
            }
        }
        next_frame().await;
    }
}
