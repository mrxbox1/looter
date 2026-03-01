use macroquad::prelude::*;

// keyboard config stuff
const PLAYER_RIGHT:     macroquad::input::KeyCode = KeyCode::D;
const PLAYER_LEFT:      macroquad::input::KeyCode = KeyCode::A;
const PLAYER_UP:        macroquad::input::KeyCode = KeyCode::W;
const PLAYER_DOWN:      macroquad::input::KeyCode = KeyCode::S;

// window stuff
const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;



// player
struct Player {
    pos_x: f32,
    pos_y: f32,
    speed: f32,
    texture: Texture2D
}



// player render functions
fn render_player(player: &Player) {
    draw_rectangle(player.pos_x, player.pos_y, 32.0, 32.0, YELLOW);
    draw_texture(&player.texture, player.pos_x, player.pos_y, WHITE);
}

fn update_player(player: &mut Player, deltatime: &f32) {
    if is_key_down(PLAYER_RIGHT) {
        player.pos_x += player.speed * deltatime
    }
    if is_key_down(PLAYER_LEFT) {
        player.pos_x -= player.speed * deltatime
    }
    if is_key_down(PLAYER_UP) {
        player.pos_y -= player.speed * deltatime
    }
    if is_key_down(PLAYER_DOWN) {
        player.pos_y += player.speed * deltatime
    }
    
    player.pos_x = clamp(player.pos_x, 0.0, WINDOW_WIDTH as f32 - 32.0);
    player.pos_y = clamp(player.pos_y, 0.0, WINDOW_HEIGHT as f32 - 32.0);
}



// game init
#[macroquad::main("Looter",                             // window title
                  WINDOW_WIDTH, WINDOW_HEIGHT,          // window width, height
                  false,                                // scaling for high DPI
                  false,                                // fullscreen
                  1,                                    // MSAA sample count
                  true)]                                // window resizable
async fn main() {
    
    // do this so we don't get visual garbage
    set_default_filter_mode(FilterMode::Nearest);
    request_new_screen_size(WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32);
    

    // player struct
    let mut player = Player {
        pos_x: 0.0,
        pos_y: 0.0,
        speed: 150.0,
        texture: load_texture("textures/tposeguy.png").await.unwrap()
    };
    
    
    // gameloop
    loop {
        // update deltatime
        let deltatime: f32 = get_frame_time();


        // clear the background
        clear_background(GRAY);

        draw_rectangle(0.0, 0.0, WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32, RED);

        
        // render and update the player
        render_player(&player);
        update_player(&mut player, &deltatime);

        
        // draw the version text
        draw_text("Looter v0.69", 20.0, 20.0, 30.0, BLACK);
        draw_text(&player.pos_x.to_string(), 69.0, 69.0, 30.0, BLACK);
        draw_text(&player.pos_y.to_string(), 69.0, 90.0, 30.0, BLACK);

        
        // next frame
        next_frame().await
    }
}
