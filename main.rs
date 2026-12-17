use macroquad::prelude::*;

const W: f32 = 1200.0;
const H: f32 = 800.0;
const PLAYER_SPEED: f32 = 235.0;

#[derive(Clone, Copy, PartialEq)]
enum Screen { Menu, Playing, Won, Lost }

struct Fuse { pos: Vec2, taken: bool }

fn window_conf() -> Conf {
    Conf {
        window_title: "MIK_KR GAMES | DEAD SIGNAL".to_owned(),
        window_width: 1200,
        window_height: 800,
        window_resizable: true,
        ..Default::default()
    }
}

fn draw_centered(text: &str, y: f32, size: f32, color: Color) {
    let d = measure_text(text, None, size as u16, 1.0);
    draw_text(text, W * 0.5 - d.width * 0.5, y, size, color);
}

fn reset_game(player: &mut Vec2, enemy: &mut Vec2, fuses: &mut Vec<Fuse>, health: &mut f32) {
    *player = vec2(105.0, 105.0);
    *enemy = vec2(1060.0, 680.0);
    *health = 100.0;
    *fuses = vec![
        Fuse { pos: vec2(280.0, 150.0), taken: false },
        Fuse { pos: vec2(565.0, 300.0), taken: false },
        Fuse { pos: vec2(970.0, 170.0), taken: false },
        Fuse { pos: vec2(250.0, 650.0), taken: false },
        Fuse { pos: vec2(850.0, 620.0), taken: false },
    ];
}

fn main() {
    macroquad::Window::from_config(window_conf(), async_main());
}

async fn async_main() {
    let mut screen = Screen::Menu;
    let mut player = vec2(105.0, 105.0);
    let mut enemy = vec2(1060.0, 680.0);
    let mut health = 100.0;
    let mut fuses = Vec::new();
    reset_game(&mut player, &mut enemy, &mut fuses, &mut health);
    let mut facing = vec2(1.0, 0.0);
    let mut elapsed = 0.0f32;

    loop {
        let dt = get_frame_time().min(0.04);
        elapsed += dt;

        let sw = screen_width();
        let sh = screen_height();
        let cam = Camera2D {
            target: vec2(W * 0.5, H * 0.5),
            zoom: vec2(2.0 / W, -2.0 / H),
            ..Default::default()
        };
        set_camera(&cam);

        match screen {
            Screen::Menu => {
                clear_background(Color::from_rgba(5, 8, 15, 255));
                for i in 0..18 {
                    let x = ((i as f32 * 83.0 + elapsed * (8.0 + (i % 3) as f32 * 4.0)) % W);
                    draw_circle(x, 80.0 + (i as f32 * 47.0) % 680.0, 1.5, Color::from_rgba(80, 160, 180, 100));
                }
                draw_rectangle(0.0, 0.0, W, H, Color::from_rgba(0, 0, 0, 95));
                draw_centered("MIK_KR GAMES", 250.0, 66.0, Color::from_rgba(90, 225, 235, 255));
                draw_centered("PRESENTS", 295.0, 20.0, GRAY);
                draw_centered("DEAD SIGNAL", 405.0, 58.0, WHITE);
                draw_centered("THE FACILITY IS NOT EMPTY.", 450.0, 20.0, Color::from_rgba(220, 70, 70, 255));
                let pulse = 190.0 + (elapsed * 3.0).sin() * 35.0;
                draw_centered("TAP TO START", 570.0, 30.0, Color::from_rgba(90, pulse as u8, 220, 255));
                draw_centered("TOUCH LEFT SIDE TO MOVE  |  HOLD RIGHT SIDE TO SPRINT", 650.0, 18.0, LIGHTGRAY);
                draw_centered("Collect 5 fuses. Reach the exit. Avoid the creature.", 685.0, 17.0, GRAY);
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
                    reset_game(&mut player, &mut enemy, &mut fuses, &mut health);
                    screen = Screen::Playing;
                }
            }
            Screen::Playing => {
                clear_background(Color::from_rgba(8, 12, 18, 255));

                // Industrial facility floor
                draw_rectangle(35.0, 35.0, W - 70.0, H - 70.0, Color::from_rgba(22, 29, 37, 255));
                for x in (55..1150).step_by(50) {
                    draw_line(x as f32, 40.0, x as f32, 760.0, 1.0, Color::from_rgba(45, 56, 65, 100));
                }
                for y in (55..780).step_by(50) {
                    draw_line(40.0, y as f32, 1160.0, y as f32, 1.0, Color::from_rgba(45, 56, 65, 100));
                }

                // Walls and equipment blocks
                let walls = [
                    Rect::new(190.0, 220.0, 270.0, 32.0),
                    Rect::new(470.0, 220.0, 32.0, 250.0),
                    Rect::new(650.0, 90.0, 32.0, 250.0),
                    Rect::new(760.0, 350.0, 300.0, 32.0),
                    Rect::new(180.0, 480.0, 32.0, 180.0),
                    Rect::new(390.0, 550.0, 250.0, 32.0),
                    Rect::new(890.0, 500.0, 32.0, 190.0),
                ];
                for r in walls {
                    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(55, 68, 78, 255));
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(110, 130, 140, 255));
                }

                // Exit
                let exit_color = if fuses.iter().all(|f| f.taken) { GREEN } else { Color::from_rgba(130, 45, 45, 255) };
                draw_rectangle(1080.0, 340.0, 55.0, 110.0, exit_color);
                draw_rectangle_lines(1080.0, 340.0, 55.0, 110.0, 4.0, WHITE);
                draw_text("EXIT", 1081.0, 325.0, 18.0, WHITE);

                // Player movement
                let mut dir = Vec2::ZERO;
                if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { dir.y -= 1.0; }
                if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { dir.y += 1.0; }
                if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { dir.x -= 1.0; }
                if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { dir.x += 1.0; }

                // Touch controls: drag on the left half to move; hold the right half to sprint.
                let (mx, my) = mouse_position();
                let tx = mx / screen_width() * W;
                let ty = my / screen_height() * H;
                let touching = is_mouse_button_down(MouseButton::Left);
                let mut touch_sprint = false;
                if touching {
                    if tx < W * 0.48 {
                        let center = vec2(W * 0.20, H * 0.78);
                        let delta = vec2(tx, ty) - center;
                        if delta.length() > 12.0 { dir = delta.normalize(); }
                    } else if tx > W * 0.70 && ty > H * 0.55 {
                        touch_sprint = true;
                    }
                }
                if dir.length() > 0.0 {
                    dir = dir.normalize();
                    facing = dir;
                    let sprint = if is_key_down(KeyCode::LeftShift) || touch_sprint { 1.55 } else { 1.0 };
                    player += dir * PLAYER_SPEED * sprint * dt;
                }
                player.x = player.x.clamp(55.0, 1145.0);
                player.y = player.y.clamp(55.0, 745.0);

                // Collect fuses
                for f in &mut fuses {
                    if !f.taken {
                        draw_circle(f.pos.x, f.pos.y, 13.0, Color::from_rgba(255, 190, 60, 55));
                        draw_circle(f.pos.x, f.pos.y, 7.0, GOLD);
                        if player.distance(f.pos) < 24.0 { f.taken = true; }
                    }
                }

                // Creature follows the player
                let to_player = player - enemy;
                let distance = to_player.length();
                if distance < 490.0 && distance > 1.0 {
                    let speed = if distance < 110.0 { 112.0 } else { 82.0 };
                    enemy += to_player.normalize() * speed * dt;
                } else {
                    enemy.x += (elapsed * 0.8).sin() * 18.0 * dt;
                }
                draw_circle(enemy.x, enemy.y, 22.0, Color::from_rgba(130, 15, 25, 90));
                draw_circle(enemy.x, enemy.y, 14.0, Color::from_rgba(90, 12, 20, 255));
                draw_circle(enemy.x - 5.0, enemy.y - 3.0, 3.0, RED);
                draw_circle(enemy.x + 5.0, enemy.y - 3.0, 3.0, RED);

                // Player and flashlight beam
                draw_circle(player.x, player.y, 75.0, Color::from_rgba(70, 150, 180, 18));
                draw_line(player.x, player.y, player.x + facing.x * 150.0, player.y + facing.y * 150.0, 5.0, Color::from_rgba(170, 220, 230, 65));
                draw_circle(player.x, player.y, 12.0, Color::from_rgba(110, 220, 235, 255));
                draw_circle(player.x - 3.0, player.y - 3.0, 3.0, WHITE);

                if distance < 27.0 {
                    health -= 42.0 * dt;
                } else if distance > 90.0 {
                    health = (health + 3.0 * dt).min(100.0);
                }
                if health <= 0.0 { screen = Screen::Lost; }

                if fuses.iter().all(|f| f.taken) && player.distance(vec2(1105.0, 395.0)) < 65.0 {
                    screen = Screen::Won;
                }

                // On-screen touch-control hints
                draw_circle(W * 0.20, H * 0.78, 64.0, Color::from_rgba(160, 210, 220, 35));
                draw_circle(W * 0.20, H * 0.78, 34.0, Color::from_rgba(160, 210, 220, 45));
                draw_circle(W * 0.84, H * 0.78, 52.0, Color::from_rgba(220, 180, 100, 45));
                draw_text("MOVE", W * 0.20 - 25.0, H * 0.78 + 6.0, 18.0, LIGHTGRAY);
                draw_text("SPRINT", W * 0.84 - 30.0, H * 0.78 + 6.0, 18.0, LIGHTGRAY);

                // HUD
                draw_rectangle(0.0, 0.0, W, 62.0, Color::from_rgba(0, 0, 0, 190));
                draw_text("DEAD SIGNAL", 28.0, 39.0, 25.0, WHITE);
                let count = fuses.iter().filter(|f| f.taken).count();
                draw_text(&format!("FUSES: {}/5", count), 430.0, 39.0, 22.0, GOLD);
                draw_text(&format!("HEALTH: {}%", health.max(0.0) as i32), 760.0, 39.0, 22.0,
                    if health < 35.0 { RED } else { GREEN });
                draw_text("ESC: MENU", 1020.0, 39.0, 18.0, LIGHTGRAY);
                if count < 5 {
                    draw_text("Find the 5 fuses. The exit is locked.", 28.0, 785.0, 18.0, LIGHTGRAY);
                } else {
                    draw_text("POWER RESTORED. GET TO THE EXIT!", 28.0, 785.0, 18.0, GREEN);
                }
                if is_key_pressed(KeyCode::Escape) { screen = Screen::Menu; }
            }
            Screen::Won => {
                clear_background(Color::from_rgba(5, 15, 12, 255));
                draw_centered("SIGNAL RESTORED", 290.0, 56.0, GREEN);
                draw_centered("YOU MADE IT OUT. THIS TIME.", 355.0, 25.0, WHITE);
                draw_centered("MIK_KR GAMES", 440.0, 30.0, Color::from_rgba(90, 225, 235, 255));
                draw_centered("PRESS ENTER TO PLAY AGAIN", 560.0, 23.0, LIGHTGRAY);
                if is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) {
                    reset_game(&mut player, &mut enemy, &mut fuses, &mut health);
                    screen = Screen::Playing;
                }
            }
            Screen::Lost => {
                clear_background(Color::from_rgba(20, 3, 7, 255));
                draw_centered("SIGNAL LOST", 290.0, 66.0, RED);
                draw_centered("SOMETHING FOUND YOU.", 355.0, 27.0, WHITE);
                draw_centered("MIK_KR GAMES", 440.0, 30.0, Color::from_rgba(90, 225, 235, 255));
                draw_centered("PRESS ENTER TO TRY AGAIN", 560.0, 23.0, LIGHTGRAY);
                if is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) {
                    reset_game(&mut player, &mut enemy, &mut fuses, &mut health);
                    screen = Screen::Playing;
                }
            }
        }

        set_default_camera();
        // Small resize hint when the window is unusually small
        if sw < 700.0 || sh < 450.0 {
            draw_text("For the best view, enlarge the game window.", 12.0, sh - 14.0, 16.0, WHITE);
        }
        next_frame().await;
    }
}
