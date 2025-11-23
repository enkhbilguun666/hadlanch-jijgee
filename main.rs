// ==========================================
// FARMER'S JOURNEY v2.0 - ACTUALLY FUN!
// Now with: Goals, Challenges, Progression!
// ==========================================

use macroquad::prelude::*;

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

#[derive(PartialEq, Clone, Copy)]
enum GameState {
    Menu,
    Playing,
    Paused,
    GameOver,
}

#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Grass,
    Rock,
    Mountain,
    Water,
    Road,
    City,
    Field,
    Sand,
    Forest,
}

#[derive(Clone, Copy, PartialEq)]
enum CropType {
    Wheat,
    Corn,
    Carrot,
    Tomato,
    Potato,
}

impl CropType {
    fn grow_time(&self) -> f32 {
        match self {
            CropType::Wheat => 8.0,
            CropType::Corn => 12.0,
            CropType::Carrot => 6.0,
            CropType::Tomato => 10.0,
            CropType::Potato => 7.0,
        }
    }

    fn sell_price(&self) -> i32 {
        match self {
            CropType::Wheat => 5,
            CropType::Corn => 8,
            CropType::Carrot => 3,
            CropType::Tomato => 6,
            CropType::Potato => 4,
        }
    }

    fn seed_cost(&self) -> i32 {
        match self {
            CropType::Wheat => 3,
            CropType::Corn => 5,
            CropType::Carrot => 2,
            CropType::Tomato => 4,
            CropType::Potato => 3,
        }
    }

    fn color(&self) -> Color {
        match self {
            CropType::Wheat => GOLD,
            CropType::Corn => YELLOW,
            CropType::Carrot => ORANGE,
            CropType::Tomato => RED,
            CropType::Potato => Color::from_rgba(139, 115, 85, 255),
        }
    }

    fn name(&self) -> &str {
        match self {
            CropType::Wheat => "Wheat",
            CropType::Corn => "Corn",
            CropType::Carrot => "Carrot",
            CropType::Tomato => "Tomato",
            CropType::Potato => "Potato",
        }
    }

    fn emoji(&self) -> &str {
        match self {
            CropType::Wheat => "🌾",
            CropType::Corn => "🌽",
            CropType::Carrot => "🥕",
            CropType::Tomato => "🍅",
            CropType::Potato => "🥔",
        }
    }

    fn all() -> Vec<CropType> {
        vec![
            CropType::Wheat,
            CropType::Corn,
            CropType::Carrot,
            CropType::Tomato,
            CropType::Potato,
        ]
    }
}

#[derive(Clone)]
struct Crop {
    tx: i32,
    ty: i32,
    planted_at: f64,
    crop_type: CropType,
}

#[derive(Clone)]
struct Quest {
    description: String,
    target: i32,
    progress: i32,
    reward: i32,
    completed: bool,
}

impl Quest {
    fn new(description: String, target: i32, reward: i32) -> Self {
        Self {
            description,
            target,
            progress: 0,
            reward,
            completed: false,
        }
    }
}

struct GameMap {
    width: i32,
    height: i32,
    tiles: Vec<Tile>,
    tile_size: f32,
}

impl GameMap {
    fn new(width: i32, height: i32, tile_size: f32) -> Self {
        let mut tiles = vec![Tile::Grass; (width * height) as usize];

        // Create boundaries with mountains
        for x in 0..width {
            tiles[x as usize] = Tile::Mountain;
            tiles[((height - 1) * width + x) as usize] = Tile::Mountain;
        }
        for y in 0..height {
            tiles[(y * width) as usize] = Tile::Mountain;
            tiles[(y * width + width - 1) as usize] = Tile::Mountain;
        }

        // River
        let mut river_x = (width / 3) as i32;
        for y in 5..(height - 5) {
            for dx in -2..=2 {
                let x = (river_x + dx).clamp(3, width - 4);
                let idx = (y * width + x) as usize;
                tiles[idx] = if dx.abs() < 2 { Tile::Water } else { Tile::Sand };
            }
            if rand::gen_range(0, 100) < 30 {
                river_x += rand::gen_range(-1, 2);
            }
            river_x = river_x.clamp(5, width - 6);
        }

        // Mountain clusters
        for _ in 0..(width * height / 80) {
            let cx = rand::gen_range(5, width - 5);
            let cy = rand::gen_range(5, height - 5);
            let r = rand::gen_range(2, 4);
            for y in (cy - r).max(5)..=(cy + r).min(height - 6) {
                for x in (cx - r).max(5)..=(cx + r).min(width - 6) {
                    let dist = ((x - cx).pow(2) + (y - cy).pow(2)) as f32;
                    if dist < (r * r) as f32 && rand::gen_range(0, 100) < 70 {
                        tiles[(y * width + x) as usize] = Tile::Mountain;
                    }
                }
            }
        }

        // Forests
        for _ in 0..(width * height / 100) {
            let cx = rand::gen_range(5, width - 5);
            let cy = rand::gen_range(5, height - 5);
            let r = rand::gen_range(2, 4);
            for y in (cy - r).max(5)..=(cy + r).min(height - 6) {
                for x in (cx - r).max(5)..=(cx + r).min(width - 6) {
                    if tiles[(y * width + x) as usize] == Tile::Grass && rand::gen_range(0, 100) < 60 {
                        tiles[(y * width + x) as usize] = Tile::Forest;
                    }
                }
            }
        }

        // Scattered rocks
        for _ in 0..(width * height / 20) {
            let x = rand::gen_range(5, width - 5);
            let y = rand::gen_range(5, height - 5);
            if tiles[(y * width + x) as usize] == Tile::Grass {
                tiles[(y * width + x) as usize] = Tile::Rock;
            }
        }

        // Road
        let midy = height / 2;
        for x in 3..(width - 3) {
            for dy in -1..=1 {
                let ny = (midy + dy).clamp(3, height - 4);
                tiles[(ny * width + x) as usize] = Tile::Road;
            }
        }

        // Cities
        let cities = 3;
        for i in 0..cities {
            let cx = ((width - 10) / cities) * (i + 1);
            for dy in -2..=2 {
                for dx in -3..=3 {
                    let nx = (cx + dx).clamp(5, width - 6);
                    let ny = (midy + dy).clamp(3, height - 4);
                    tiles[(ny * width + nx) as usize] = Tile::City;
                }
            }
        }

        Self {
            width,
            height,
            tiles,
            tile_size,
        }
    }

    fn tile_at_world(&self, wx: f32, wy: f32) -> Option<Tile> {
        if wx < 0.0 || wy < 0.0 {
            return None;
        }
        let tx = (wx / self.tile_size).floor() as i32;
        let ty = (wy / self.tile_size).floor() as i32;
        self.tile_at(tx, ty)
    }

    fn tile_at(&self, tx: i32, ty: i32) -> Option<Tile> {
        if tx < 0 || ty < 0 || tx >= self.width || ty >= self.height {
            return None;
        }
        Some(self.tiles[(ty * self.width + tx) as usize])
    }

    fn set_tile(&mut self, tx: i32, ty: i32, t: Tile) {
        if tx < 0 || ty < 0 || tx >= self.width || ty >= self.height {
            return;
        }
        self.tiles[(ty * self.width + tx) as usize] = t;
    }
}

struct Inventory {
    seeds: [i32; 5],
}

impl Inventory {
    fn new() -> Self {
        Self {
            seeds: [10, 5, 15, 3, 8],
        }
    }

    fn has_seeds(&self, crop_type: CropType) -> bool {
        self.seeds[crop_type as usize] > 0
    }

    fn remove_seed(&mut self, crop_type: CropType) {
        self.seeds[crop_type as usize] -= 1;
    }

    fn add_seeds(&mut self, crop_type: CropType, amount: i32) {
        self.seeds[crop_type as usize] += amount;
    }

    fn get_count(&self, crop_type: CropType) -> i32 {
        self.seeds[crop_type as usize]
    }
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    color: Color,
}

impl Particle {
    fn new(x: f32, y: f32, color: Color) -> Self {
        Self {
            x,
            y,
            vx: rand::gen_range(-2.0, 2.0),
            vy: rand::gen_range(-3.0, -1.0),
            life: 1.0,
            color,
        }
    }

    fn update(&mut self, dt: f32) {
        self.x += self.vx;
        self.y += self.vy;
        self.vy += 0.2;
        self.life -= dt * 2.0;
    }

    fn draw(&self, camera_x: f32, camera_y: f32) {
        let alpha = self.life.max(0.0);
        let mut col = self.color;
        col.a = alpha;
        draw_circle(self.x - camera_x, self.y - camera_y, 3.0, col);
    }
}

#[macroquad::main("🌾 Farmer's Journey v2.0")]
async fn main() {
    let mut game_state = GameState::Menu;
    let mut camera_x = 0.0f32;
    let mut camera_y = 0.0f32;

    let tile_size = 48.0;
    let map_w = 60;
    let map_h = 40;
    let mut map = GameMap::new(map_w, map_h, tile_size);

    // Start player in safe zone
    let mut player_x = map_w as f32 * tile_size / 2.0;
    let mut player_y = map_h as f32 * tile_size / 2.0;
    let base_speed = 220.0;
    let mut coins: i32 = 50;
    let mut inventory = Inventory::new();
    let mut selected_crop = CropType::Wheat;

    let mut crops: Vec<Crop> = Vec::new();
    let mut particles: Vec<Particle> = Vec::new();
    let mut message = String::new();
    let mut message_timer = 0.0f32;

    let mut total_harvested = 0;
    let mut total_planted = 0;
    let mut day = 1;
    let mut day_timer = 0.0f32;
    let mut game_time = 0.0f32;
    let mut high_score = 0;
    
    // QUESTS SYSTEM
    let mut quests: Vec<Quest> = vec![
        Quest::new("Plant 10 crops".to_string(), 10, 50),
        Quest::new("Harvest 5 crops".to_string(), 5, 30),
        Quest::new("Earn 100 coins".to_string(), 100, 100),
        Quest::new("Clear 3 rocks".to_string(), 3, 40),
        Quest::new("Reach Day 3".to_string(), 3, 75),
    ];
    let mut rocks_cleared = 0;
    
    // SEASON CHALLENGES
    let mut season_target = 20; // Must harvest X crops per season
    let mut season_time = 120.0; // 2 minutes per season
    let mut season_timer = season_time;
    let mut season = 1;

    loop {
        let dt = get_frame_time();
        game_time += dt;

        let cycle_time = 90.0;
        let time_of_day = (day_timer % cycle_time) / cycle_time;
        let is_night = time_of_day > 0.5 && time_of_day < 0.9;
        let is_dawn = time_of_day > 0.9 || time_of_day < 0.1;

        let sky_color = if is_night {
            Color::from_rgba(10, 10, 30, 255)
        } else if is_dawn {
            lerp_color(
                Color::from_rgba(10, 10, 30, 255),
                Color::from_rgba(135, 206, 235, 255),
                ((time_of_day - 0.9) * 10.0).min(1.0).max(0.0),
            )
        } else {
            Color::from_rgba(135, 206, 235, 255)
        };

        clear_background(sky_color);

        if message_timer > 0.0 {
            message_timer -= dt;
        }

        particles.retain_mut(|p| {
            p.update(dt);
            p.life > 0.0
        });

        match game_state {
            GameState::Menu => {
                for i in 0..20 {
                    let x = (game_time * 20.0 + i as f32 * 60.0) % screen_width();
                    let y = (game_time * 15.0 + i as f32 * 40.0) % screen_height();
                    let alpha = ((game_time * 2.0 + i as f32) as f32).sin() * 0.3 + 0.4;
                    draw_circle(x, y, 3.0, Color::new(1.0, 1.0, 1.0, alpha));
                }

                let title_y = screen_height() / 2.0 - 220.0;
                draw_text(
                    "🌾 HADLANCH JIJGEE 🌾",
                    screen_width() / 2.0 - 340.0,
                    title_y,
                    64.0,
                    GOLD,
                );

                draw_text(
                    "THE FARMING CHALLENGE",
                    screen_width() / 2.0 - 200.0,
                    title_y + 60.0,
                    32.0,
                    WHITE,
                );

                let box_x = screen_width() / 2.0 - 400.0;
                let box_y = screen_height() / 2.0 - 120.0;
                draw_rectangle(box_x, box_y, 800.0, 450.0, Color::from_rgba(0, 0, 0, 220));
                draw_rectangle_lines(box_x, box_y, 800.0, 450.0, 3.0, GOLD);

                let mut y_offset = box_y + 40.0;
                
                draw_text("🎯 GAME MODES:", box_x + 40.0, y_offset, 28.0, GOLD);
                y_offset += 50.0;

                draw_text("🏆 SEASON CHALLENGE MODE", box_x + 50.0, y_offset, 24.0, GREEN);
                y_offset += 35.0;
                draw_text(&format!("→ Harvest {} crops before time runs out!", season_target), box_x + 60.0, y_offset, 20.0, WHITE);
                y_offset += 30.0;
                draw_text("→ Complete quests for bonus rewards!", box_x + 60.0, y_offset, 20.0, WHITE);
                y_offset += 30.0;
                draw_text("→ Each season gets HARDER and FASTER!", box_x + 60.0, y_offset, 20.0, WHITE);
                y_offset += 30.0;
                draw_text("→ Beat your high score!", box_x + 60.0, y_offset, 20.0, WHITE);
                
                y_offset += 50.0;
                draw_text("🎮 CONTROLS:", box_x + 40.0, y_offset, 24.0, YELLOW);
                y_offset += 35.0;
                draw_text("WASD - Move | E - Plant | H - Harvest", box_x + 50.0, y_offset, 20.0, WHITE);
                y_offset += 30.0;
                draw_text("1/2/3/4/5 - Select crop | B/N/M/K/L - Buy seeds", box_x + 50.0, y_offset, 20.0, WHITE);
                y_offset += 30.0;
                draw_text("R - Clear rock (5 coins) | ESC - Pause", box_x + 50.0, y_offset, 20.0, WHITE);

                y_offset += 50.0;
                if high_score > 0 {
                    draw_text(&format!("🏆 YOUR HIGH SCORE: {} crops", high_score), box_x + 200.0, y_offset, 24.0, GOLD);
                    y_offset += 35.0;
                }

                let pulse = ((game_time * 3.0).sin() * 0.5 + 0.5) as f32;
                let start_y = box_y + 430.0;
                draw_text(
                    "Press SPACE or ENTER to START CHALLENGE!",
                    screen_width() / 2.0 - 300.0,
                    start_y,
                    32.0 + pulse * 4.0,
                    Color::new(0.0, pulse, 0.0, 1.0),
                );

                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    game_state = GameState::Playing;
                    // Reset game
                    coins = 50;
                    inventory = Inventory::new();
                    crops.clear();
                    particles.clear();
                    total_harvested = 0;
                    total_planted = 0;
                    day = 1;
                    day_timer = 0.0;
                    season = 1;
                    season_timer = season_time;
                    season_target = 20;
                    rocks_cleared = 0;
                    quests = vec![
                        Quest::new("Plant 10 crops".to_string(), 10, 50),
                        Quest::new("Harvest 5 crops".to_string(), 5, 30),
                        Quest::new("Earn 100 coins".to_string(), 100, 100),
                        Quest::new("Clear 3 rocks".to_string(), 3, 40),
                        Quest::new("Reach Day 3".to_string(), 3, 75),
                    ];
                    message = format!("🌟 SEASON {} START! Harvest {} crops in {} seconds!", season, season_target, season_time as i32);
                    message_timer = 5.0;
                }
            }

            GameState::Playing => {
                day_timer += dt;
                season_timer -= dt;

                // Check season completion
                if total_harvested >= season_target {
                    season += 1;
                    season_target += 10; // Get harder
                    season_time = (season_time * 0.9).max(60.0); // Get faster
                    season_timer = season_time;
                    coins += 100 * season;
                    message = format!("🎉 SEASON {} COMPLETE! Bonus: {} coins! New target: {} crops!", season, 100 * season, season_target);
                    message_timer = 5.0;
                    total_harvested = 0; // Reset for new season
                }

                // Season time limit - GAME OVER
                if season_timer <= 0.0 && total_harvested < season_target {
                    game_state = GameState::GameOver;
                    if total_planted > high_score {
                        high_score = total_planted;
                    }
                }

                if day_timer >= cycle_time {
                    day += 1;
                    day_timer = 0.0;
                    // Update quest
                    if let Some(quest) = quests.iter_mut().find(|q| q.description.contains("Reach Day")) {
                        quest.progress = day;
                        if quest.progress >= quest.target && !quest.completed {
                            quest.completed = true;
                            coins += quest.reward;
                            message = format!("✅ Quest Complete! +{} coins!", quest.reward);
                            message_timer = 3.0;
                        }
                    }
                }

                // Crop selection
                if is_key_pressed(KeyCode::Key1) {
                    selected_crop = CropType::Wheat;
                    message = format!("Selected: {} Wheat", CropType::Wheat.emoji());
                    message_timer = 1.0;
                }
                if is_key_pressed(KeyCode::Key2) {
                    selected_crop = CropType::Corn;
                    message = format!("Selected: {} Corn", CropType::Corn.emoji());
                    message_timer = 1.0;
                }
                if is_key_pressed(KeyCode::Key3) {
                    selected_crop = CropType::Carrot;
                    message = format!("Selected: {} Carrot", CropType::Carrot.emoji());
                    message_timer = 1.0;
                }
                if is_key_pressed(KeyCode::Key4) {
                    selected_crop = CropType::Tomato;
                    message = format!("Selected: {} Tomato", CropType::Tomato.emoji());
                    message_timer = 1.0;
                }
                if is_key_pressed(KeyCode::Key5) {
                    selected_crop = CropType::Potato;
                    message = format!("Selected: {} Potato", CropType::Potato.emoji());
                    message_timer = 1.0;
                }

                // Movement
                let mut move_x = 0.0;
                let mut move_y = 0.0;
                if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                    move_y -= 1.0;
                }
                if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                    move_y += 1.0;
                }
                if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                    move_x -= 1.0;
                }
                if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                    move_x += 1.0;
                }

                if move_x != 0.0 && move_y != 0.0 {
                    let inv = 1.0 / 1.4142135;
                    move_x *= inv;
                    move_y *= inv;
                }

                let current_tile = map.tile_at_world(player_x, player_y).unwrap_or(Tile::Grass);
                let mut speed_factor = 1.0;
                match current_tile {
                    Tile::Water => speed_factor = 0.4,
                    Tile::Sand => speed_factor = 0.7,
                    Tile::Road => speed_factor = 1.5,
                    Tile::Forest => speed_factor = 0.6,
                    Tile::Mountain | Tile::Rock => speed_factor = 0.0,
                    _ => {}
                }

                let desired_x = player_x + move_x * base_speed * speed_factor * dt;
                let desired_y = player_y + move_y * base_speed * speed_factor * dt;

                // BOUNDARY CHECK - Can't escape map
                let min_x = tile_size * 2.0;
                let max_x = (map_w - 2) as f32 * tile_size;
                let min_y = tile_size * 2.0;
                let max_y = (map_h - 2) as f32 * tile_size;

                let bounded_x = desired_x.clamp(min_x, max_x);
                let bounded_y = desired_y.clamp(min_y, max_y);

                let tile_candidate = map.tile_at_world(bounded_x, bounded_y).unwrap_or(Tile::Grass);
                if tile_candidate != Tile::Mountain && tile_candidate != Tile::Rock {
                    player_x = bounded_x;
                    player_y = bounded_y;
                }

                // Camera
                let target_cam_x = player_x - screen_width() / 2.0;
                let target_cam_y = player_y - screen_height() / 2.0;
                camera_x += (target_cam_x - camera_x) * 0.12;
                camera_y += (target_cam_y - camera_y) * 0.12;

                // Plant
                if is_key_pressed(KeyCode::E) {
                    if inventory.has_seeds(selected_crop) {
                        if let Some(Tile::Grass) = map.tile_at_world(player_x, player_y) {
                            let tx = (player_x / tile_size).floor() as i32;
                            let ty = (player_y / tile_size).floor() as i32;
                            
                            let already_planted = crops.iter().any(|c| c.tx == tx && c.ty == ty);
                            
                            if !already_planted {
                                map.set_tile(tx, ty, Tile::Field);
                                crops.push(Crop {
                                    tx,
                                    ty,
                                    planted_at: get_time(),
                                    crop_type: selected_crop,
                                });
                                inventory.remove_seed(selected_crop);
                                total_planted += 1;
                                
                                // Update quest
                                if let Some(quest) = quests.iter_mut().find(|q| q.description.contains("Plant")) {
                                    quest.progress = total_planted;
                                    if quest.progress >= quest.target && !quest.completed {
                                        quest.completed = true;
                                        coins += quest.reward;
                                        message = format!("✅ Quest Complete! +{} coins!", quest.reward);
                                        message_timer = 3.0;
                                    }
                                }
                                
                                for _ in 0..8 {
                                    particles.push(Particle::new(
                                        tx as f32 * tile_size + tile_size / 2.0,
                                        ty as f32 * tile_size + tile_size / 2.0,
                                        Color::from_rgba(139, 90, 43, 255),
                                    ));
                                }
                            }
                        }
                    }
                }

                // Harvest
                if is_key_pressed(KeyCode::H) {
                    let px = (player_x / tile_size).round() as i32;
                    let py = (player_y / tile_size).round() as i32;
                    let mut harvested_count = 0;
                    let mut earned = 0;
                    
                    let mut to_remove = Vec::new();
                    
                    for (idx, c) in crops.iter().enumerate() {
                        if (c.tx - px).abs() <= 1 && (c.ty - py).abs() <= 1 {
                            let age = (get_time() - c.planted_at) as f32;
                            if age >= c.crop_type.grow_time() {
                                let price = c.crop_type.sell_price();
                                coins += price;
                                earned += price;
                                harvested_count += 1;
                                total_harvested += 1;
                                to_remove.push(idx);

                                for _ in 0..12 {
                                    particles.push(Particle::new(
                                        c.tx as f32 * tile_size + tile_size / 2.0,
                                        c.ty as f32 * tile_size + tile_size / 2.0,
                                        c.crop_type.color(),
                                    ));
                                }
                            }
                        }
                    }
                    
                    for idx in to_remove.iter().rev() {
                        let crop = crops.remove(*idx);
                        map.set_tile(crop.tx, crop.ty, Tile::Grass);
                    }
                    
                    if harvested_count > 0 {
                        message = format!("🎉 +{} crops! +{} coins! ({}/{})", harvested_count, earned, total_harvested, season_target);
                        message_timer = 2.5;
                        
                        // Update quests
                        if let Some(quest) = quests.iter_mut().find(|q| q.description.contains("Harvest")) {
                            quest.progress += harvested_count;
                            if quest.progress >= quest.target && !quest.completed {
                                quest.completed = true;
                                coins += quest.reward;
                                message = format!("✅ Quest Complete! +{} coins!", quest.reward);
                                message_timer = 3.0;
                            }
                        }
                        if let Some(quest) = quests.iter_mut().find(|q| q.description.contains("Earn")) {
                            quest.progress = coins;
                            if quest.progress >= quest.target && !quest.completed {
                                quest.completed = true;
                                coins += quest.reward;
                                message = format!("✅ Quest Complete! +{} coins!", quest.reward);
                                message_timer = 3.0;
                            }
                        }
                    }
                }

                // Clear rock
                if is_key_pressed(KeyCode::R) {
                    let px = (player_x / tile_size).round() as i32;
                    let py = (player_y / tile_size).round() as i32;
                    let mut cleared = false;
                    
                    'outer: for ty in (py - 1)..=(py + 1) {
                        for tx in (px - 1)..=(px + 1) {
                            if map.tile_at(tx, ty) == Some(Tile::Rock) {
                                if coins >= 5 {
                                    map.set_tile(tx, ty, Tile::Grass);
                                    coins -= 5;
                                    cleared = true;
                                    rocks_cleared += 1;
                                    message = "💎 Rock cleared! -5 coins".to_string();
                                    message_timer = 2.0;
                                    
                                    // Update quest
                                    if let Some(quest) = quests.iter_mut().find(|q| q.description.contains("Clear")) {
                                        quest.progress = rocks_cleared;
                                        if quest.progress >= quest.target && !quest.completed {
                                            quest.completed = true;
                                            coins += quest.reward;
                                            message = format!("✅ Quest Complete! +{} coins!", quest.reward);
                                            message_timer = 3.0;
                                        }
                                    }
                                    
                                    for _ in 0..10 {
                                        particles.push(Particle::new(
                                            tx as f32 * tile_size + tile_size / 2.0,
                                            ty as f32 * tile_size + tile_size / 2.0,
                                            Color::from_rgba(120, 110, 100, 255),
                                        ));
                                    }
                                    break 'outer;
                                } else {
                                    message = "❌ Need 5 coins to clear rocks!".to_string();
                                    message_timer = 2.0;
                                    break 'outer;
                                }
                            }
                        }
                    }
                }

                // City shop
                let (player_tile_x, player_tile_y) = (
                    (player_x / tile_size).floor() as i32,
                    (player_y / tile_size).floor() as i32,
                );
                let in_city = map.tile_at(player_tile_x, player_tile_y) == Some(Tile::City);

                // Render map
                let left = (camera_x / tile_size).floor() as i32 - 2;
                let top = (camera_y / tile_size).floor() as i32 - 2;
                let cols = (screen_width() / tile_size).ceil() as i32 + 4;
                let rows = (screen_height() / tile_size).ceil() as i32 + 4;

                for y in top..(top + rows) {
                    for x in left..(left + cols) {
                        if x < 0 || y < 0 || x >= map.width || y >= map.height {
                            continue;
                        }
                        let t = map.tile_at(x, y).unwrap_or(Tile::Grass);
                        let screen_x = x as f32 * tile_size - camera_x;
                        let screen_y = y as f32 * tile_size - camera_y;
                        
                        match t {
                            Tile::Grass => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(60, 160, 60, 255));
                            }
                            Tile::Water => {
                                let wave = ((game_time * 2.0 + x as f32 + y as f32) as f32).sin() * 10.0;
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(40, (120.0 + wave) as u8, 200, 230));
                            }
                            Tile::Sand => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(238, 214, 175, 255));
                            }
                            Tile::Rock => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(120, 110, 100, 255));
                                draw_circle(screen_x + tile_size * 0.5, screen_y + tile_size * 0.45, tile_size * 0.22, Color::from_rgba(90, 80, 70, 255));
                            }
                            Tile::Mountain => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(90, 90, 120, 255));
                                draw_triangle(
                                    vec2(screen_x, screen_y + tile_size),
                                    vec2(screen_x + tile_size * 0.5, screen_y + tile_size * 0.1),
                                    vec2(screen_x + tile_size, screen_y + tile_size),
                                    Color::from_rgba(70, 70, 90, 255),
                                );
                            }
                            Tile::Road => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(140, 120, 90, 255));
                            }
                            Tile::City => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(200, 120, 90, 255));
                                draw_rectangle(screen_x + 8.0, screen_y + 8.0, tile_size - 16.0, tile_size - 16.0, Color::from_rgba(150, 90, 70, 255));
                            }
                            Tile::Field => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(100, 200, 120, 255));
                            }
                            Tile::Forest => {
                                draw_rectangle(screen_x, screen_y, tile_size, tile_size, Color::from_rgba(34, 139, 34, 255));
                            }
                        }
                    }
                }

                // Draw crops
                for c in &crops {
                    let cx = c.tx as f32 * tile_size + tile_size * 0.5 - camera_x;
                    let cy = c.ty as f32 * tile_size + tile_size * 0.5 - camera_y;
                    let age = (get_time() - c.planted_at) as f32;
                    let grow_time = c.crop_type.grow_time();
                    let progress = (age / grow_time).clamp(0.0, 1.0);
                    
                    let size = tile_size * (0.15 + progress * 0.3);
                    let bob = ((game_time * 3.0 + c.tx as f32) as f32).sin() * 2.0;
                    
                    let growth_color = lerp_color(
                        Color::from_rgba(139, 90, 43, 255),
                        c.crop_type.color(),
                        progress.powf(0.7),
                    );
                    
                    draw_circle(cx, cy + bob, size, growth_color);
                    
                    if progress >= 1.0 {
                        let sparkle = ((game_time * 5.0 + c.tx as f32) as f32).sin() * 0.5 + 0.5;
                        draw_circle(cx - size * 0.8, cy - size * 0.8 + bob, 4.0 + sparkle * 2.0, YELLOW);
                        draw_text("!", cx - 8.0, cy - size - 8.0 + bob, 32.0, GOLD);
                    }
                }

                // Draw particles
                for p in &particles {
                    p.draw(camera_x, camera_y);
                }

                // Draw player
                let player_screen_x = player_x - camera_x;
                let player_screen_y = player_y - camera_y;
                let player_bob = (game_time * 4.0).sin() * 1.5;

                // Shadow
                for i in 0..3 {
                    draw_circle(
                        player_screen_x,
                        player_screen_y + 8.0,
                        tile_size * 0.25 - i as f32 * 2.0,
                        Color::from_rgba(0, 0, 0, 40 - i as u8 * 10),
                    );
                }

                draw_circle(player_screen_x, player_screen_y + player_bob, tile_size * 0.32, Color::from_rgba(220, 220, 250, 255));
                draw_circle(player_screen_x, player_screen_y - tile_size * 0.18 + player_bob, tile_size * 0.14, Color::from_rgba(255, 200, 170, 255));
                
                // Hat
                draw_rectangle(player_screen_x - tile_size * 0.22, player_screen_y - tile_size * 0.38 + player_bob, tile_size * 0.44, tile_size * 0.08, Color::from_rgba(139, 90, 43, 255));

                // HUD
                let hud_width = 280.0;
                let hud_height = 220.0;
                draw_rectangle(15.0, 15.0, hud_width, hud_height, Color::from_rgba(0, 0, 0, 220));
                draw_rectangle_lines(15.0, 15.0, hud_width, hud_height, 3.0, GOLD);

                let mut text_y = 40.0;
                draw_text(&format!("💰 Coins: {}", coins), 25.0, text_y, 20.0, GOLD);
                text_y += 25.0;
                draw_text(&format!("📅 Day: {}", day), 25.0, text_y, 18.0, WHITE);
                text_y += 25.0;
                draw_text(&format!("🌱 Planted: {}", total_planted), 25.0, text_y, 18.0, WHITE);
                text_y += 30.0;
                
                draw_text("🌾 Seeds:", 25.0, text_y, 18.0, LIGHTGRAY);
                text_y += 25.0;
                for crop_type in CropType::all() {
                    let count = inventory.get_count(crop_type);
                    let color = if crop_type == selected_crop { GREEN } else { WHITE };
                    draw_text(&format!("{} {}", crop_type.emoji(), count), 30.0, text_y, 16.0, color);
                    text_y += 22.0;
                }

                // SEASON CHALLENGE BOX
                let season_box_width = 400.0;
                let season_box_x = screen_width() / 2.0 - season_box_width / 2.0;
                let season_box_y = 15.0;
                
                let urgency_color = if season_timer < 30.0 {
                    RED
                } else if season_timer < 60.0 {
                    ORANGE
                } else {
                    GREEN
                };
                
                draw_rectangle(season_box_x, season_box_y, season_box_width, 100.0, Color::from_rgba(0, 0, 0, 230));
                draw_rectangle_lines(season_box_x, season_box_y, season_box_width, 100.0, 3.0, urgency_color);
                
                draw_text(&format!("🏆 SEASON {} CHALLENGE", season), season_box_x + 80.0, season_box_y + 30.0, 24.0, GOLD);
                draw_text(&format!("Target: {}/{} crops", total_harvested, season_target), season_box_x + 20.0, season_box_y + 60.0, 20.0, WHITE);
                draw_text(&format!("⏰ Time: {}s", season_timer.max(0.0) as i32), season_box_x + 250.0, season_box_y + 60.0, 20.0, urgency_color);
                
                // Progress bar
                let bar_width = 350.0;
                let bar_x = season_box_x + 25.0;
                let bar_y = season_box_y + 75.0;
                draw_rectangle(bar_x, bar_y, bar_width, 15.0, Color::from_rgba(50, 50, 50, 255));
                let progress_width = (total_harvested as f32 / season_target as f32 * bar_width).min(bar_width);
                draw_rectangle(bar_x, bar_y, progress_width, 15.0, GREEN);

                // QUESTS BOX
                let quest_box_width = 350.0;
                let quest_box_x = screen_width() - quest_box_width - 20.0;
                let quest_box_y = 15.0;
                let quest_box_height = 200.0;
                
                draw_rectangle(quest_box_x, quest_box_y, quest_box_width, quest_box_height, Color::from_rgba(0, 0, 0, 220));
                draw_rectangle_lines(quest_box_x, quest_box_y, quest_box_width, quest_box_height, 3.0, GOLD);
                
                draw_text("📜 QUESTS", quest_box_x + 120.0, quest_box_y + 30.0, 22.0, GOLD);
                
                let mut quest_y = quest_box_y + 55.0;
                for quest in &quests {
                    let color = if quest.completed { GREEN } else { WHITE };
                    let status = if quest.completed { "✅" } else { "⏳" };
                    draw_text(&format!("{} {} ({}/{})", status, quest.description, quest.progress.min(quest.target), quest.target), quest_box_x + 15.0, quest_y, 16.0, color);
                    quest_y += 25.0;
                }

                // City shop
                if in_city {
                    let shop_width = 380.0;
                    let shop_height = 240.0;
                    let shop_x = screen_width() / 2.0 - shop_width / 2.0;
                    let shop_y = screen_height() - shop_height - 20.0;

                    draw_rectangle(shop_x, shop_y, shop_width, shop_height, Color::from_rgba(0, 0, 0, 240));
                    draw_rectangle_lines(shop_x, shop_y, shop_width, shop_height, 3.0, GOLD);

                    let mut shop_y_offset = shop_y + 30.0;
                    draw_text("🏪 CITY SEED SHOP", shop_x + 90.0, shop_y_offset, 24.0, GOLD);
                    shop_y_offset += 35.0;

                    let crops_and_keys = [
                        (CropType::Wheat, "B"),
                        (CropType::Corn, "N"),
                        (CropType::Carrot, "M"),
                        (CropType::Tomato, "K"),
                        (CropType::Potato, "L"),
                    ];

                    for (crop_type, key) in &crops_and_keys {
                        let cost = crop_type.seed_cost();
                        let affordable = coins >= cost;
                        let color = if affordable { WHITE } else { GRAY };
                        
                        draw_text(&format!("{} {} ({}c/5 seeds) [{}]", crop_type.emoji(), crop_type.name(), cost, key), shop_x + 20.0, shop_y_offset, 18.0, color);
                        shop_y_offset += 28.0;

                        let key_code = match *key {
                            "B" => Some(KeyCode::B),
                            "N" => Some(KeyCode::N),
                            "M" => Some(KeyCode::M),
                            "K" => Some(KeyCode::K),
                            "L" => Some(KeyCode::L),
                            _ => None,
                        };

                        if let Some(kc) = key_code {
                            if is_key_pressed(kc) {
                                if coins >= cost {
                                    coins -= cost;
                                    inventory.add_seeds(*crop_type, 5);
                                    message = format!("✅ Bought 5 {} seeds!", crop_type.emoji());
                                    message_timer = 2.0;
                                } else {
                                    message = format!("❌ Need {} coins!", cost);
                                    message_timer = 2.0;
                                }
                            }
                        }
                    }
                }

                // Message
                if message_timer > 0.0 {
                    let alpha = (message_timer / 2.0).min(1.0);
                    let msg_dims = measure_text(&message, None, 24, 1.0);
                    let msg_x = screen_width() / 2.0 - msg_dims.width / 2.0 - 20.0;
                    let msg_y = screen_height() - 100.0;
                    
                    draw_rectangle(msg_x, msg_y, msg_dims.width + 40.0, 55.0, Color::new(0.0, 0.0, 0.0, 0.9 * alpha));
                    draw_rectangle_lines(msg_x, msg_y, msg_dims.width + 40.0, 55.0, 2.0, Color::new(1.0, 0.84, 0.0, alpha));
                    draw_text(&message, msg_x + 20.0, msg_y + 35.0, 24.0, Color::new(1.0, 1.0, 1.0, alpha));
                }

                // Minimap
                let mm_w = 200.0;
                let mm_h = 133.0;
                let mm_x = 15.0;
                let mm_y = screen_height() - mm_h - 15.0;
                
                draw_rectangle(mm_x - 3.0, mm_y - 3.0, mm_w + 6.0, mm_h + 6.0, GOLD);
                draw_rectangle(mm_x, mm_y, mm_w, mm_h, Color::from_rgba(20, 20, 20, 240));
                
                for y in 0..map.height {
                    for x in 0..map.width {
                        let t = map.tile_at(x, y).unwrap_or(Tile::Grass);
                        let rx = mm_x + (x as f32 / map.width as f32) * mm_w;
                        let ry = mm_y + (y as f32 / map.height as f32) * mm_h;
                        let col = match t {
                            Tile::Grass => Color::from_rgba(80, 160, 80, 255),
                            Tile::Mountain => Color::from_rgba(90, 90, 120, 255),
                            Tile::Water => Color::from_rgba(40, 120, 200, 220),
                            Tile::City => Color::from_rgba(255, 140, 0, 255),
                            Tile::Field => Color::from_rgba(100, 255, 120, 255),
                            _ => Color::from_rgba(60, 140, 60, 255),
                        };
                        draw_rectangle(rx, ry, mm_w / map.width as f32 + 1.0, mm_h / map.height as f32 + 1.0, col);
                    }
                }
                
                let pmx = mm_x + (player_x / (map.width as f32 * tile_size)) * mm_w;
                let pmy = mm_y + (player_y / (map.height as f32 * tile_size)) * mm_h;
                draw_circle(pmx, pmy, 4.0, ORANGE);

                if is_night {
                    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.1, 0.55));
                    
                    for i in 0..60 {
                        let x = (i * 137 + 50) % screen_width() as i32;
                        let y = (i * 217 + 30) % screen_height() as i32;
                        let twinkle = ((game_time * 3.0 + i as f32 * 0.5) as f32).sin() * 0.5 + 0.5;
                        draw_circle(x as f32, y as f32, 1.5, Color::new(1.0, 1.0, 1.0, twinkle * 0.9));
                    }
                }

                if is_key_pressed(KeyCode::Escape) {
                    game_state = GameState::Paused;
                }
            }

            GameState::Paused => {
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::from_rgba(0, 0, 0, 180));

                let pause_width = 500.0;
                let pause_height = 350.0;
                let pause_x = screen_width() / 2.0 - pause_width / 2.0;
                let pause_y = screen_height() / 2.0 - pause_height / 2.0;

                draw_rectangle(pause_x, pause_y, pause_width, pause_height, Color::from_rgba(0, 0, 0, 240));
                draw_rectangle_lines(pause_x, pause_y, pause_width, pause_height, 4.0, GOLD);

                let mut info_y = pause_y + 60.0;
                draw_text("⏸️ PAUSED", pause_x + 150.0, info_y, 48.0, GOLD);
                
                info_y += 70.0;
                draw_text(&format!("Season: {} | Crops: {}/{}", season, total_harvested, season_target), pause_x + 80.0, info_y, 22.0, WHITE);
                info_y += 35.0;
                draw_text(&format!("Coins: {} | Planted: {}", coins, total_planted), pause_x + 100.0, info_y, 22.0, WHITE);
                info_y += 35.0;
                draw_text(&format!("Time Left: {}s", season_timer.max(0.0) as i32), pause_x + 120.0, info_y, 22.0, ORANGE);
                
                info_y += 60.0;
                draw_text("Press ESC to Resume", pause_x + 120.0, info_y, 26.0, GREEN);
                
                info_y += 40.0;
                draw_text("Press Q to Quit to Menu", pause_x + 105.0, info_y, 22.0, LIGHTGRAY);

                if is_key_pressed(KeyCode::Escape) {
                    game_state = GameState::Playing;
                }
                if is_key_pressed(KeyCode::Q) {
                    game_state = GameState::Menu;
                }
            }

            GameState::GameOver => {
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::from_rgba(0, 0, 0, 200));

                let over_width = 600.0;
                let over_height = 400.0;
                let over_x = screen_width() / 2.0 - over_width / 2.0;
                let over_y = screen_height() / 2.0 - over_height / 2.0;

                draw_rectangle(over_x, over_y, over_width, over_height, Color::from_rgba(20, 0, 0, 240));
                draw_rectangle_lines(over_x, over_y, over_width, over_height, 5.0, RED);

                let mut info_y = over_y + 70.0;
                draw_text("⏰ TIME'S UP!", over_x + 150.0, info_y, 56.0, RED);
                
                info_y += 80.0;
                draw_text(&format!("You reached SEASON {}", season), over_x + 150.0, info_y, 28.0, GOLD);
                info_y += 45.0;
                draw_text(&format!("Total Planted: {} crops", total_planted), over_x + 140.0, info_y, 24.0, WHITE);
                info_y += 35.0;
                draw_text(&format!("Coins Earned: {}", coins), over_x + 180.0, info_y, 24.0, YELLOW);
                info_y += 45.0;
                
                if total_planted > high_score {
                    draw_text("🎉 NEW HIGH SCORE! 🎉", over_x + 140.0, info_y, 28.0, GOLD);
                } else {
                    draw_text(&format!("High Score: {}", high_score), over_x + 180.0, info_y, 24.0, LIGHTGRAY);
                }
                
                info_y += 60.0;
                let pulse = ((game_time * 3.0).sin() * 0.3 + 0.7) as f32;
                draw_text("Press SPACE to Try Again", over_x + 130.0, info_y, 26.0, Color::new(0.0, pulse, 0.0, 1.0));

                if is_key_pressed(KeyCode::Space) {
                    game_state = GameState::Menu;
                }
            }
        }

        next_frame().await;
    }
}