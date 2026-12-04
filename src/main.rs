use display_info::DisplayInfo;
use macroquad::prelude::*;

const PALETTE: [Color; 9] = [
    Color::from_hex(0xFF4D4D),
    Color::from_hex(0xFFA64D),
    Color::from_hex(0xA6FF4D),
    Color::from_hex(0x4DFF4D),
    Color::from_hex(0x4DFFA6),
    Color::from_hex(0x4DA6FF),
    Color::from_hex(0x4D4DFF),
    Color::from_hex(0xA64DFF),
    Color::from_hex(0xFF4DA6),

];

fn get_window_config() -> Conf {
    let (_screen_w, screen_h) = DisplayInfo::all()
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.is_primary)
        .map(|d| (d.width, d.height))
        .unwrap_or((1920, 1080));

    let win_h = (screen_h as f32 * 0.5) as i32;
    let win_w = ((win_h as f32) * (4.0 / 3.0)) as i32;

    Conf {
        window_title: "DVD".to_owned(),
        window_width: win_w,
        window_height: win_h,
        window_resizable: false,
        high_dpi: true,
        ..Default::default()
    }
}

fn random_diagonal_velocity(speed: f32) -> Vec2 {
    let quadrant = rand::gen_range(0, 4) as f32;
    let margin = 0.35;
    let angle = quadrant * std::f32::consts::FRAC_PI_2
        + rand::gen_range(margin, std::f32::consts::FRAC_PI_2 - margin);
    vec2(angle.cos(), angle.sin()) * speed
}

fn main() {
    macroquad::Window::from_config(get_window_config(), amain());
}

async fn amain() {
    if let Ok(displays) = DisplayInfo::all() {
        if let Some(primary) = displays.into_iter().find(|d| d.is_primary) {
            let win_w = screen_width() as u32;
            let win_h = screen_height() as u32;
            let pos_x = (primary.width - win_w) / 2;
            let pos_y = (primary.height - win_h) / 2;
            miniquad::window::set_window_position(pos_x, pos_y);
        }
    }

    rand::srand(miniquad::date::now() as u64);

    let texture = load_texture("assets/dvd_logo.png")
        .await
        .expect("Failed to load assets/dvd_logo.png");
    texture.set_filter(FilterMode::Linear);

    let logo_w = screen_width() * 0.18;
    let logo_h = logo_w * (texture.height() / texture.width());

    let mut pos = vec2(
        (screen_width() - logo_w) * 0.5,
        (screen_height() - logo_h) * 0.5,
    );
    let speed = screen_width() * 0.3;
    let mut vel = random_diagonal_velocity(speed);
    let mut color_idx = 0;

    loop {
        let dt = get_frame_time();
        pos += vel * dt;

        let mut bounced = false;

        if pos.x <= 0.0 {
            pos.x = 0.0;
            vel.x = vel.x.abs();
            bounced = true;
        } else if pos.x + logo_w >= screen_width() {
            pos.x = screen_width() - logo_w;
            vel.x = -vel.x.abs();
            bounced = true;
        }

        if pos.y <= 0.0 {
            pos.y = 0.0;
            vel.y = vel.y.abs();
            bounced = true;
        } else if pos.y + logo_h >= screen_height() {
            pos.y = screen_height() - logo_h;
            vel.y = -vel.y.abs();
            bounced = true;
        }

        if bounced {
            let mut rand_color = rand::gen_range(0, PALETTE.len());
            while rand_color == color_idx {
                rand_color = rand::gen_range(0, PALETTE.len());
            }
            color_idx = rand_color;
        }

        clear_background(BLACK);
        draw_texture_ex(
            &texture,
            pos.x,
            pos.y,
            PALETTE[color_idx],
            DrawTextureParams {
                dest_size: Some(vec2(logo_w, logo_h)),
                ..Default::default()
            },
        );

        next_frame().await;
    }
}