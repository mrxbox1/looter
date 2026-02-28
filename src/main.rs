use macroquad::prelude::*;

struct Player {
    pos_x: f32,
    pos_y: f32
}



fn render_player(player: &Player) {
    draw_rectangle(player.pos_x, player.pos_y, 32.0, 32.0, YELLOW);
}



#[macroquad::main("Looter")]
async fn main() {
    
    let player = Player {
        pos_x: 0.0,
        pos_y: 0.0
    };

    loop {
        // clear the background
        clear_background(GRAY);

        
        // render the player
        render_player(&player);

        
        // draw the version text
        draw_text("Looter v0.69", 20.0, 20.0, 30.0, BLACK);

        
        // next frame
        next_frame().await
    }
}
