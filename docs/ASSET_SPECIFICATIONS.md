# Breakout Game Asset Specifications

## Visual Assets (Sprites)

### 1. **Ball**
- **Dimensions**: 16x16 pixels
- **Format**: PNG with transparency
- **Style**: Circle with slight gradient or glow effect
- **Color**: White or light gray with optional colored glow
- **Variations** (optional):
  - `ball_normal.png` - Default ball
  - `ball_fire.png` - Power-up state (red/orange)
  - `ball_ice.png` - Slow-motion power-up (blue)

### 2. **Paddle**
- **Dimensions**: 120x20 pixels (normal size)
- **Format**: PNG with transparency
- **Style**: Rounded rectangle with metallic or glossy finish
- **Color**: Blue-gray gradient (#4466AA to #6688CC)
- **Variations**:
  - `paddle_normal.png` - Default paddle (120x20)
  - `paddle_wide.png` - Extended paddle power-up (180x20)
  - `paddle_narrow.png` - Reduced paddle (80x20)
  - `paddle_sticky.png` - Sticky paddle power-up (120x20, green tint)

### 3. **Bricks**
- **Dimensions**: 80x30 pixels each
- **Format**: PNG with transparency
- **Style**: Rectangular with slight bevel/3D effect and subtle texture
- **Required Colors**:
  - `brick_red.png` - Red brick (#FF4444)
  - `brick_orange.png` - Orange brick (#FF8844)
  - `brick_yellow.png` - Yellow brick (#FFDD44)
  - `brick_green.png` - Green brick (#44FF44)
  - `brick_blue.png` - Blue brick (#4488FF)
  - `brick_purple.png` - Purple brick (#8844FF)
  - `brick_gray.png` - Unbreakable brick (#888888)
- **Damage States** (optional):
  - `brick_cracked_1.png` - First hit on multi-hit brick
  - `brick_cracked_2.png` - Second hit on multi-hit brick

### 4. **Walls**
- **Dimensions**: 
  - Side walls: 10x768 pixels
  - Top wall: 1024x10 pixels
- **Format**: PNG with or without transparency
- **Style**: Metallic or stone texture
- **Files**:
  - `wall_vertical.png` - For left/right walls
  - `wall_horizontal.png` - For top wall

### 5. **Background**
- **Dimensions**: 1024x768 pixels
- **Format**: PNG or JPG
- **Style**: Dark space theme or abstract pattern
- **File**: `background.png`
- **Alternatives** (optional):
  - `background_menu.png` - Menu screen background
  - `background_level_1.png` - Level 1 background
  - `background_level_2.png` - Level 2 background

### 6. **Power-ups** (Optional for future)
- **Dimensions**: 32x32 pixels
- **Format**: PNG with transparency
- **Files**:
  - `powerup_multiball.png` - Split ball into 3
  - `powerup_wide_paddle.png` - Extend paddle width
  - `powerup_laser.png` - Shoot lasers from paddle
  - `powerup_slow.png` - Slow down ball
  - `powerup_life.png` - Extra life

### 7. **UI Elements**
- **Heart/Life Icon**: 24x24 pixels
  - `heart_full.png` - Active life
  - `heart_empty.png` - Lost life
- **Score Numbers**: 20x28 pixels per digit (optional, can use system font)
  - `numbers_0-9.png` - Sprite sheet with digits

### 8. **Particle Effects** (Optional)
- **Dimensions**: 8x8 or 16x16 pixels
- **Format**: PNG with transparency
- **Files**:
  - `particle_spark.png` - For brick destruction
  - `particle_star.png` - For power-up collection
  - `particle_trail.png` - For ball trail effect

## Audio Assets (Future Addition)

### Sound Effects
1. **ball_hit_paddle.wav** - Ball bounces off paddle
2. **ball_hit_wall.wav** - Ball hits wall
3. **brick_hit.wav** - Ball hits brick (not destroyed)
4. **brick_destroy.wav** - Brick destroyed
5. **powerup_collect.wav** - Power-up collected
6. **life_lost.wav** - Ball lost
7. **game_over.wav** - Game over sound
8. **victory.wav** - Level complete
9. **menu_select.wav** - Menu navigation

### Music
1. **menu_theme.ogg** - Menu background music
2. **game_theme.ogg** - Main gameplay music
3. **victory_theme.ogg** - Victory screen music

## Asset Organization

```
assets/
├── sprites/
│   ├── ball/
│   │   └── ball_normal.png
│   ├── paddle/
│   │   └── paddle_normal.png
│   ├── bricks/
│   │   ├── brick_red.png
│   │   ├── brick_orange.png
│   │   ├── brick_yellow.png
│   │   ├── brick_green.png
│   │   ├── brick_blue.png
│   │   ├── brick_purple.png
│   │   └── brick_gray.png
│   ├── walls/
│   │   ├── wall_vertical.png
│   │   └── wall_horizontal.png
│   ├── ui/
│   │   ├── heart_full.png
│   │   └── heart_empty.png
│   └── background.png
├── audio/
│   ├── sfx/
│   │   ├── ball_hit_paddle.wav
│   │   ├── ball_hit_wall.wav
│   │   ├── brick_hit.wav
│   │   └── brick_destroy.wav
│   └── music/
│       └── game_theme.ogg
└── fonts/
    └── score_font.ttf (optional)
```

## Technical Requirements

### Sprite Requirements
- **File Format**: PNG with alpha channel for transparency
- **Color Mode**: RGBA (32-bit)
- **Compression**: Optimize file size while maintaining quality
- **Pixel Art Style**: Clean, crisp edges if going for retro look
- **Modern Style**: Smooth gradients and effects if going for polished look

### Performance Considerations
- Keep individual sprite files small (< 50KB each)
- Use sprite sheets for animations if applicable
- Background can be larger (< 500KB)
- Consider using 9-slice sprites for UI elements that need to scale

## Minimum Required Assets to Start

To get the game running with custom graphics, you minimally need:
1. `ball_normal.png` (16x16)
2. `paddle_normal.png` (120x20)
3. 6 brick colors (80x30 each)
4. `background.png` (1024x768)

All other assets can be added incrementally to enhance the game's visual appeal.

## Notes for Asset Creation

1. **Consistency**: Maintain a consistent art style across all assets
2. **Contrast**: Ensure good contrast between game elements and background
3. **Readability**: Game elements should be clearly distinguishable
4. **Scalability**: Design assets that look good at different resolutions
5. **Color Blind Friendly**: Consider using patterns or symbols in addition to colors for brick differentiation