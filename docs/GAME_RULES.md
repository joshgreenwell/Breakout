# Breakout Game Rules

## Game Overview
Breakout is a classic arcade game where the player controls a paddle to bounce a ball and break bricks arranged at the top of the screen. The objective is to break all breakable bricks without letting the ball fall below the paddle.

## Core Components

### 1. Game Field
- **Dimensions**: Fixed rectangular playing area
- **Boundaries**: Ball bounces off top and side walls, bottom is open
- **Coordinate System**: Origin (0,0) at top-left corner

### 2. Paddle
- **Movement**: Horizontal only, controlled by player input
- **Constraints**: Cannot move beyond screen boundaries
- **Size**: Fixed width and height
- **Speed**: Constant movement speed

### 3. Ball
- **Movement**: Continuous diagonal movement at constant speed
- **Initial State**: Starts attached to paddle
- **Launch**: Player initiates ball movement (spacebar or click)
- **Physics**: Elastic collisions with walls, paddle, and bricks

### 4. Bricks
- **Layout**: Grid arrangement at top of screen
- **Types**:
  - Normal Bricks: Destroyed with one hit
  - Hard Bricks: Require multiple hits (change color on hit)
  - Unbreakable Bricks: Cannot be destroyed (optional)
- **Scoring**: Different point values based on brick type and row

## Game Rules

### Starting the Game
1. Ball begins attached to the center of the paddle
2. Player can move paddle left/right before launching
3. Press spacebar (or designated key) to launch ball at 45° angle
4. Ball automatically launches after timeout (optional)

### During Gameplay
1. **Paddle Control**: 
   - Move left/right using arrow keys or A/D keys
   - Paddle movement is constrained to screen width
   
2. **Ball Physics**:
   - Ball travels at constant speed
   - Bounces off walls, paddle, and bricks
   - Angle of reflection depends on impact point on paddle:
     - Center hit: straight up
     - Edge hit: sharper angle
   
3. **Brick Destruction**:
   - Ball destroys brick on contact (or damages if multi-hit)
   - Destroyed bricks disappear and add to score
   - Ball bounces back after hitting brick

### Collision Rules

#### Wall Collisions
- **Top Wall**: Ball reverses vertical velocity
- **Side Walls**: Ball reverses horizontal velocity
- **Bottom**: Ball is lost (see Life System)

#### Paddle Collisions
- Ball must hit top surface of paddle to bounce
- Bounce angle varies based on hit position:
  - Far left: -60° to -45°
  - Left-center: -45° to -30°
  - Center: -30° to 30° (mostly vertical)
  - Right-center: 30° to 45°
  - Far right: 45° to 60°

#### Brick Collisions
- Determine which side of brick was hit
- Reverse appropriate velocity component
- Remove brick (or damage if multi-hit)
- Award points

### Life System
1. Player starts with 3 lives
2. Lose a life when ball falls below paddle
3. After losing life:
   - Ball resets to paddle
   - Player can reposition before launching
4. Game Over when all lives are lost

### Scoring System
- **Brick Values**:
  - Top rows (red): 7 points
  - Upper-middle rows (orange): 5 points
  - Lower-middle rows (green): 3 points
  - Bottom rows (yellow): 1 point
- **Bonus Points**:
  - Clearing a row: +25 bonus
  - Clearing all bricks: +100 bonus
  - Speed bonus: Points based on completion time

### Win/Loss Conditions
- **Win**: All breakable bricks destroyed
- **Loss**: All lives depleted
- **Continue**: Optional continue system with score reset

### Difficulty Progression
1. **Speed Increase**: Ball speed increases after certain score thresholds
2. **Paddle Size**: Paddle may shrink at higher levels
3. **Brick Patterns**: More complex arrangements in later levels
4. **Power-ups** (Optional):
   - Multi-ball: Split ball into multiple balls
   - Wide paddle: Temporary paddle expansion
   - Slow ball: Temporary speed reduction
   - Extra life: Add one life

## Controls
- **Left Arrow / A**: Move paddle left
- **Right Arrow / D**: Move paddle right
- **Spacebar**: Launch ball / Start game
- **P**: Pause game
- **ESC**: Open menu / Quit
- **R**: Restart level (after game over)

## Game States
1. **Menu**: Initial state, game selection
2. **Ready**: Ball on paddle, waiting for launch
3. **Playing**: Ball in motion, game active
4. **Paused**: Game temporarily suspended
5. **Game Over**: All lives lost
6. **Victory**: All bricks cleared
7. **High Score**: Score entry (if applicable)

## Technical Requirements
- Consistent frame rate (60 FPS target)
- Smooth collision detection
- No ball tunneling through objects
- Responsive controls with no input lag
- Clear visual feedback for all interactions