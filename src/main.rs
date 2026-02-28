use macroquad::prelude::*;

struct Player {
    pos_x: f32,
    pos_y: f32,
    speed: f32
}



fn render_player(player: &Player) {
    draw_rectangle(player.pos_x, player.pos_y, 32.0, 32.0, YELLOW);
}

fn update_player(player: &mut Player, deltatime: &f32) {
    if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        player.pos_x += player.speed * deltatime
    }
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
        player.pos_x -= player.speed * deltatime
    }
    if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
        player.pos_y -= player.speed * deltatime
    }
    if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
        player.pos_y += player.speed * deltatime
    }
}


#[macroquad::main("Looter")]
async fn main() {
    
    let mut player = Player {
        pos_x: 0.0,
        pos_y: 0.0,
        speed: 150.0
    };

    loop {
        // update deltatime
        let deltatime: f32 = get_frame_time();


        // clear the background
        clear_background(GRAY);

        
        // render and update the player
        render_player(&player);
        update_player(&mut player, &deltatime);

        
        // draw the version text
        draw_text("Looter v0.69", 20.0, 20.0, 30.0, BLACK);

        
        // next frame
        next_frame().await
    }
}
