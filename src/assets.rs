//! Asset loading and management

use bevy::prelude::*;

/// Resource containing all game textures
#[derive(Resource)]
pub struct GameTextures {
    pub ball: Handle<Image>,
    pub ball_fire: Handle<Image>,
    pub ball_frost: Handle<Image>,
    pub paddle: Handle<Image>,
    pub bricks: BrickTextures,
    pub powerups: PowerupTextures,
    pub ui: UiTextures,
    pub walls: WallTextures,
    pub background: Option<Handle<Image>>,
}

/// Wall textures
pub struct WallTextures {
    pub horizontal: Handle<Image>,
    pub vertical: Handle<Image>,
}

/// UI textures
pub struct UiTextures {
    pub heart_full: Handle<Image>,
    pub heart_empty: Handle<Image>,
}

/// Powerup textures
pub struct PowerupTextures {
    pub fire_coin: Handle<Image>,
    pub frost_coin: Handle<Image>,
    pub speed_coin: Handle<Image>,
    pub multi_ball: Handle<Image>,
    pub wide_paddle: Handle<Image>,
    pub paddle_speed: Handle<Image>,
}

/// Brick textures by type
pub struct BrickTextures {
    pub red: Handle<Image>,
    pub orange: Handle<Image>,
    pub yellow: Handle<Image>,
    pub green: Handle<Image>,
    pub blue: Handle<Image>,
    pub purple: Handle<Image>,
}

impl GameTextures {
    /// Load textures or use colored fallbacks
    pub fn load_or_create_defaults(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
    ) -> Self {
        // Try to load textures from files, fall back to colored squares if not found
        let ball = Self::load_or_create_texture(
            asset_server,
            images,
            "sprites/ball/ball_normal.png",
            16,
            16,
            Color::WHITE,
        );

        let ball_fire = Self::load_or_create_texture(
            asset_server,
            images,
            "sprites/ball/ball_fire.png",
            16,
            16,
            Color::srgb(1.0, 0.5, 0.0),
        );

        let ball_frost = Self::load_or_create_texture(
            asset_server,
            images,
            "sprites/ball/ball_frost.png",
            16,
            16,
            Color::srgb(0.5, 0.8, 1.0),
        );

        let paddle = Self::load_or_create_texture(
            asset_server,
            images,
            "sprites/paddle/paddle.png",
            120,
            20,
            Color::srgb(0.3, 0.3, 0.8),
        );

        let ui = UiTextures {
            heart_full: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/ui/heart_full.png",
                32,
                32,
                Color::srgb(1.0, 0.2, 0.2),
            ),
            heart_empty: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/ui/heart_empty.png",
                32,
                32,
                Color::srgb(0.3, 0.3, 0.3),
            ),
        };

        let powerups = PowerupTextures {
            fire_coin: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/powerups/fire_coin.png",
                32,
                32,
                Color::srgb(1.0, 0.5, 0.0),
            ),
            frost_coin: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/powerups/frost_coin.png",
                32,
                32,
                Color::srgb(0.5, 0.8, 1.0),
            ),
            speed_coin: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/powerups/speed_coin.png",
                32,
                32,
                Color::srgb(1.0, 1.0, 0.0),
            ),
            multi_ball: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/powerups/multi_ball.png",
                32,
                32,
                Color::srgb(0.0, 1.0, 0.0),
            ),
            wide_paddle: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/powerups/wide_paddle.png",
                32,
                32,
                Color::srgb(0.5, 0.5, 1.0),
            ),
            paddle_speed: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/powerups/paddle_speed.png",
                32,
                32,
                Color::srgb(1.0, 0.0, 1.0),
            ),
        };

        let walls = WallTextures {
            horizontal: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/walls/wall_horizontal.png",
                100,
                10,
                Color::srgb(0.3, 0.3, 0.3),
            ),
            vertical: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/walls/wall_vertical.png",
                10,
                100,
                Color::srgb(0.3, 0.3, 0.3),
            ),
        };

        let bricks = BrickTextures {
            red: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/bricks/brick_red.png",
                80,
                30,
                Color::srgb(1.0, 0.2, 0.2),
            ),
            orange: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/bricks/brick_orange.png",
                80,
                30,
                Color::srgb(1.0, 0.6, 0.2),
            ),
            yellow: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/bricks/brick_yellow.png",
                80,
                30,
                Color::srgb(1.0, 1.0, 0.2),
            ),
            green: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/bricks/brick_green.png",
                80,
                30,
                Color::srgb(0.2, 1.0, 0.2),
            ),
            blue: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/bricks/brick_blue.png",
                80,
                30,
                Color::srgb(0.2, 0.6, 1.0),
            ),
            purple: Self::load_or_create_texture(
                asset_server,
                images,
                "sprites/bricks/brick_purple.png",
                80,
                30,
                Color::srgb(0.6, 0.2, 1.0),
            ),
        };

        // Try to load background - will return a handle even if file doesn't exist
        // Bevy will use a default texture if the file is not found
        let background = if std::path::Path::new("assets/sprites/background.png").exists() {
            Some(asset_server.load("sprites/background.png"))
        } else {
            None
        };

        Self {
            ball,
            ball_fire,
            ball_frost,
            paddle,
            bricks,
            powerups,
            ui,
            walls,
            background,
        }
    }

    /// Load texture from file or create a colored rectangle as fallback
    fn load_or_create_texture(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
        path: &str,
        width: u32,
        height: u32,
        color: Color,
    ) -> Handle<Image> {
        // First, try to load the asset
        let full_path = format!("assets/{path}");

        // Check if file exists (this is a simplified check)
        if std::path::Path::new(&full_path).exists() {
            // Load needs an owned string or &'static str
            asset_server.load(path.to_string())
        } else {
            // Create a colored rectangle as fallback
            Self::create_colored_texture(images, width, height, color)
        }
    }

    /// Create a colored rectangle texture
    fn create_colored_texture(
        images: &mut Assets<Image>,
        width: u32,
        height: u32,
        color: Color,
    ) -> Handle<Image> {
        let size = (width * height * 4) as usize;
        let mut data = vec![0u8; size];

        let [r, g, b, a] = color.to_srgba().to_u8_array();

        for i in (0..size).step_by(4) {
            data[i] = r;
            data[i + 1] = g;
            data[i + 2] = b;
            data[i + 3] = a;
        }

        let image = Image::new(
            bevy::render::render_resource::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            data,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::render::render_asset::RenderAssetUsages::RENDER_WORLD,
        );

        images.add(image)
    }

    /// Get brick texture by type
    pub fn get_brick_texture(&self, brick_type: crate::components::BrickType) -> Handle<Image> {
        match brick_type {
            crate::components::BrickType::Red => self.bricks.red.clone(),
            crate::components::BrickType::Orange => self.bricks.orange.clone(),
            crate::components::BrickType::Yellow => self.bricks.yellow.clone(),
            crate::components::BrickType::Green => self.bricks.green.clone(),
            crate::components::BrickType::Blue => self.bricks.blue.clone(),
            crate::components::BrickType::Purple => self.bricks.purple.clone(),
        }
    }

    /// Get powerup texture by type
    pub fn get_powerup_texture(
        &self,
        powerup_type: crate::components::PowerupType,
    ) -> Handle<Image> {
        match powerup_type {
            crate::components::PowerupType::FireCoin => self.powerups.fire_coin.clone(),
            crate::components::PowerupType::FrostCoin => self.powerups.frost_coin.clone(),
            crate::components::PowerupType::SpeedCoin => self.powerups.speed_coin.clone(),
            crate::components::PowerupType::MultiBall => self.powerups.multi_ball.clone(),
            crate::components::PowerupType::WidePaddle => self.powerups.wide_paddle.clone(),
            crate::components::PowerupType::PaddleSpeed => self.powerups.paddle_speed.clone(),
        }
    }
}

/// System to initialize game textures
pub fn load_textures_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let textures = GameTextures::load_or_create_defaults(&asset_server, &mut images);
    commands.insert_resource(textures);
}
