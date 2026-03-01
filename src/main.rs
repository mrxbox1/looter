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

// enemy
struct Enemy {
    pos_x: f32,
    pos_y: f32,
    speed: f32,
    texture: Texture2D,
    follow: i32
}

// coin
struct Coin {
    pos_x: f32,
    pos_y: f32,
    texture: Texture2D,
    gone: bool
}



// player impl
impl Player {
    fn render(&self) {
        //draw_rectangle(self.pos_x, self.pos_y, 32.0, 32.0, YELLOW);
        draw_texture(&self.texture, self.pos_x, self.pos_y, WHITE);
    }

    fn update(&mut self, deltatime: &f32) {
        if is_key_down(PLAYER_RIGHT) {
            self.pos_x += self.speed * deltatime
        }
        if is_key_down(PLAYER_LEFT) {
            self.pos_x -= self.speed * deltatime
        }
        if is_key_down(PLAYER_UP) {
            self.pos_y -= self.speed * deltatime
        }
        if is_key_down(PLAYER_DOWN) {
            self.pos_y += self.speed * deltatime
        }
        
        self.pos_x = clamp(self.pos_x, 0.0, WINDOW_WIDTH as f32 - 32.0);
        self.pos_y = clamp(self.pos_y, 0.0, WINDOW_HEIGHT as f32 - 32.0);
    }
}

// enemy impl
impl Enemy {
    fn render(&self) {
        //draw_rectangle(self.pos_x, self.pos_y, 32.0, 32.0, RED);
        draw_texture(&self.texture, self.pos_x, self.pos_y, WHITE);
    }

    fn update(&mut self, deltatime: &f32, player: &Player, gamestate: &mut i32) {
        
        // self.follow = -1? run from the player
        // otherwise, follow the player
        if self.pos_x < player.pos_x {
            self.pos_x += self.speed * deltatime * self.follow as f32
        }
        if self.pos_x > player.pos_x {
            self.pos_x -= self.speed * deltatime * self.follow as f32
        }
        if self.pos_y > player.pos_y {
            self.pos_y -= self.speed * deltatime * self.follow as f32
        }
        if self.pos_y < player.pos_y {
            self.pos_y += self.speed * deltatime * self.follow as f32
        }

        self.pos_x = clamp(self.pos_x, 0.0, WINDOW_WIDTH as f32 - 32.0);
        self.pos_y = clamp(self.pos_y, 0.0, WINDOW_HEIGHT as f32 - 32.0);

        if Rect::new(self.pos_x + 8.0, self.pos_y + 8.0, 16.0, 16.0)
            .overlaps(
                &Rect::new(player.pos_x + 8.0, player.pos_y + 8.0, 16.0, 16.0)) {
            *gamestate = 1;
        }
    }
}

impl Coin {
    fn render(&mut self, player: &Player, coincount: &mut i32) {
        if self.gone == false {

            draw_rectangle(self.pos_x, self.pos_y, 8.0, 8.0, YELLOW);
            //draw_texture(&self.texture, self.pos_x, self.pos_y, WHITE);
            
            if Rect::new(self.pos_x + 8.0, self.pos_y + 8.0, 16.0, 16.0)
                .overlaps(
                    &Rect::new(player.pos_x + 8.0, player.pos_y + 8.0, 16.0, 16.0)) {
                *coincount += 1;
                self.gone = true;
            }
        }
    }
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


    // do this so the RNG isn't the fucking same every time
    rand::srand(macroquad::miniquad::date::now() as u64);
    

    // player struct
    let mut player = Player {
        pos_x: 0.0,
        pos_y: 0.0,
        speed: 150.0,
        texture: load_texture("textures/tposeguy.png").await.unwrap()
    };


    let mut enemies: Vec<Enemy> = 
        vec![ 
            Enemy {
                pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32) + rand::gen_range(-100.0, 100.0),
                pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32) + rand::gen_range(-100.0, 100.0),
                speed: 0.0,
                texture: load_texture("textures/almond.png").await.unwrap(),
                follow: 0
            },
            Enemy {
                pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32) + rand::gen_range(-100.0, 100.0),
                pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32) + rand::gen_range(-100.0, 100.0),
                speed: 0.0,
                texture: load_texture("textures/almond.png").await.unwrap(),
                follow: 0
            },
            Enemy {
                pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32) + rand::gen_range(-100.0, 100.0),
                pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32) + rand::gen_range(-100.0, 100.0),
                speed: 0.0,
                texture: load_texture("textures/almond.png").await.unwrap(),
                follow: 0
            },
            Enemy {
                pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32) + rand::gen_range(-100.0, 100.0),
                pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32) + rand::gen_range(-100.0, 100.0),
                speed: 0.0,
                texture: load_texture("textures/almond.png").await.unwrap(),
                follow: 0
            },
            Enemy {
                pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32) + rand::gen_range(-100.0, 100.0),
                pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32) + rand::gen_range(-100.0, 100.0),
                speed: 0.0,
                texture: load_texture("textures/almond.png").await.unwrap(),
                follow: 0
            }
    ];

    let mut coins: Vec<Coin> = vec![
        Coin {
            pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32 - 32.0),
            pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32 - 32.0),
            texture: load_texture("textures/tposeguy.png").await.unwrap(),
            gone: false
        },
        Coin {
            pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32 - 32.0),
            pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32 - 32.0),
            texture: load_texture("textures/tposeguy.png").await.unwrap(),
            gone: false
        },
        Coin {
            pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32 - 32.0),
            pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32 - 32.0),
            texture: load_texture("textures/tposeguy.png").await.unwrap(),
            gone: false
        },
        Coin {
            pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32 - 32.0),
            pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32 - 32.0),
            texture: load_texture("textures/tposeguy.png").await.unwrap(),
            gone: false
        },
        Coin {
            pos_x: rand::gen_range(0.0, WINDOW_WIDTH as f32 - 32.0),
            pos_y: rand::gen_range(0.0, WINDOW_HEIGHT as f32 - 32.0),
            texture: load_texture("textures/tposeguy.png").await.unwrap(),
            gone: false
        }
    ];


    let mut gamestate: i32 = 0;
    let mut coincount: i32 = 0;
    
    
    // gameloop
    loop {
        if coincount == 5 {gamestate = 2;}

        // update deltatime
        let deltatime: f32 = get_frame_time();


        // clear the background
        clear_background(GRAY);
        
        if gamestate == 0 {
            draw_rectangle(0.0, 0.0, WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32, DARKGRAY);
        }
        if gamestate == 1 {
            draw_rectangle(0.0, 0.0, WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32, RED);
            
            // some complicated math (meth) used here to get things looking good :D
            // why do we draw the text behind the player? because it's cool as heck
            draw_text("you died :(", 
                      WINDOW_WIDTH as f32 / 2.0 - WINDOW_WIDTH as f32 * 0.2,
                      WINDOW_HEIGHT as f32 / 2.0, 
                      60.0, BLACK);
        }
        if gamestate == 2 {
            draw_rectangle(0.0, 0.0, WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32, GREEN);
            
            // some complicated math (meth) used here to get things looking good :D
            // why do we draw the text behind the player? because it's cool as heck
            draw_text("you won :D", 
                      WINDOW_WIDTH as f32 / 2.0 - WINDOW_WIDTH as f32 * 0.2,
                      WINDOW_HEIGHT as f32 / 2.0, 
                      60.0, BLACK);
        }
        
        // render the player
        player.render();
        

        // if the game is still playing
        if gamestate == 0 {
            // update the player
            player.update(&deltatime);

            // render and update enemies
            for enemy in &mut enemies {
                enemy.render();
                enemy.update(&deltatime, &player, &mut gamestate);
            }

            // render coins
            for coin in &mut coins {
                coin.render(&player, &mut coincount);
            }
        }

        
        // draw the version text
        draw_text("Looter v0.69", 20.0, 20.0, 30.0, BLACK);

        
        // next frame
        next_frame().await
    }
}
