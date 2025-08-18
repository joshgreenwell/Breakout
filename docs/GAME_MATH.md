# Breakout Game Mathematics

## Coordinate System
- **Origin**: Top-left corner (0, 0)
- **X-axis**: Increases rightward
- **Y-axis**: Increases downward
- **Units**: Pixels

## Vector Mathematics

### Position and Velocity
```
Position: P = (x, y)
Velocity: V = (vx, vy)
New Position: P' = P + V * Δt
```

Where:
- `Δt` = time delta between frames (typically 1/60 second)
- `vx` = horizontal velocity component
- `vy` = vertical velocity component

### Vector Normalization
To maintain constant ball speed:
```
Speed = |V| = √(vx² + vy²)
Normalized: V_norm = V / |V|
Scaled: V_final = V_norm * desired_speed
```

## Collision Detection

### AABB (Axis-Aligned Bounding Box) Collision
For rectangle-rectangle collision:
```
Collision occurs when:
A.left < B.right AND
A.right > B.left AND
A.top < B.bottom AND
A.bottom > B.top
```

### Ball-Rectangle Collision
Ball center: `(bx, by)`, radius: `r`
Rectangle: `(rx, ry, width, height)`

```
// Find closest point on rectangle to ball center
closest_x = clamp(bx, rx, rx + width)
closest_y = clamp(by, ry, ry + height)

// Calculate distance
distance = √((bx - closest_x)² + (by - closest_y)²)

// Collision if distance less than radius
collision = (distance < r)
```

### Clamp Function
```
clamp(value, min, max) = {
    min, if value < min
    max, if value > max
    value, otherwise
}
```

## Collision Response

### Basic Reflection
For wall collisions:
```
// Vertical wall (left/right)
V_reflected = (-vx, vy)

// Horizontal wall (top/bottom)
V_reflected = (vx, -vy)
```

### Paddle Collision with Variable Angle
```
// Calculate relative hit position (-1 to 1)
paddle_center = paddle.x + paddle.width / 2
ball_center = ball.x
relative_intersect = (ball_center - paddle_center) / (paddle.width / 2)

// Clamp to valid range
relative_intersect = clamp(relative_intersect, -1, 1)

// Calculate bounce angle (in radians)
max_bounce_angle = 75° = 5π/12 radians
bounce_angle = relative_intersect * max_bounce_angle

// New velocity components
speed = √(vx² + vy²)
new_vx = speed * sin(bounce_angle)
new_vy = -speed * cos(bounce_angle)  // Negative for upward
```

### Corner Collision Resolution
When ball hits brick/paddle corner:
```
// Vector from rectangle center to ball
dx = ball.x - rect.center_x
dy = ball.y - rect.center_y

// Normalize
length = √(dx² + dy²)
normal_x = dx / length
normal_y = dy / length

// Reflect velocity using normal
dot_product = vx * normal_x + vy * normal_y
new_vx = vx - 2 * dot_product * normal_x
new_vy = vy - 2 * dot_product * normal_y
```

## Penetration Resolution
To prevent ball from getting stuck:
```
// Calculate penetration depth
penetration = radius - distance

// Push ball out along normal
ball.x += normal_x * penetration
ball.y += normal_y * penetration
```

## Trajectory Prediction
For AI or preview lines:
```
// Predict position after n frames
future_x = current_x + vx * n * Δt
future_y = current_y + vy * n * Δt

// Ray casting for wall intersection
t_x = (wall_x - ball_x) / vx  // Time to hit vertical wall
t_y = (wall_y - ball_y) / vy  // Time to hit horizontal wall
t_collision = min(t_x, t_y)
collision_point = (ball_x + vx * t_collision, ball_y + vy * t_collision)
```

## Frame Rate Independence
To ensure consistent gameplay across different frame rates:
```
// Fixed timestep with interpolation
accumulator = 0
fixed_timestep = 1/60  // 60 FPS physics

while (accumulator >= fixed_timestep) {
    update_physics(fixed_timestep)
    accumulator -= fixed_timestep
}

// Interpolation factor for rendering
alpha = accumulator / fixed_timestep
render_position = current_position * alpha + previous_position * (1 - alpha)
```

## Brick Grid Calculations
```
// Convert world position to grid indices
grid_x = floor((world_x - grid_offset_x) / brick_width)
grid_y = floor((world_y - grid_offset_y) / brick_height)

// Convert grid indices to world position
world_x = grid_x * brick_width + grid_offset_x + brick_width / 2
world_y = grid_y * brick_height + grid_offset_y + brick_height / 2
```

## Continuous Collision Detection (CCD)
To prevent tunneling at high speeds:
```
// Ray-cast from old position to new position
ray_origin = old_position
ray_direction = new_position - old_position
ray_length = |ray_direction|

// Check intersection with all objects along ray
for each object:
    if ray_intersects_object(ray_origin, ray_direction, object):
        calculate_collision_time(t)
        store_earliest_collision()

// Move to earliest collision point
if collision_found:
    position = old_position + ray_direction * earliest_t
    handle_collision()
```

## Ball Speed Ramping
Progressive difficulty through speed increase:
```
// Linear increase
new_speed = base_speed + (level * speed_increment)

// Exponential increase
new_speed = base_speed * (speed_multiplier ^ level)

// Capped increase
new_speed = min(base_speed + (level * increment), max_speed)
```

## Scoring Mathematics
```
// Base score with multipliers
base_score = brick_value
row_bonus = 25 * rows_cleared
time_bonus = max(0, 1000 - seconds_elapsed * 10)
combo_multiplier = 1 + (consecutive_hits * 0.1)

total_score = (base_score + row_bonus) * combo_multiplier + time_bonus
```

## Random Number Generation
For ball launch angle variation:
```
// Uniform distribution
angle = min_angle + random() * (max_angle - min_angle)

// Weighted distribution (prefer center)
x = random() * 2 - 1  // -1 to 1
angle = center_angle + x * x * sign(x) * max_deviation
```

## Performance Optimizations

### Spatial Hashing
For efficient collision detection:
```
// Hash position to grid cell
hash(x, y) = floor(x / cell_size) + floor(y / cell_size) * grid_width

// Check only nearby cells
for dx in [-1, 0, 1]:
    for dy in [-1, 0, 1]:
        check_cell(current_x + dx, current_y + dy)
```

### Early Exit Conditions
```
// Bounding sphere check before detailed collision
distance_squared = (dx * dx + dy * dy)
if distance_squared > (r1 + r2)²:
    return no_collision  // Skip detailed check
```

## Constants and Typical Values
```
GRAVITY = 0  // No gravity in classic Breakout
BALL_RADIUS = 5-8 pixels
BALL_SPEED = 200-400 pixels/second
PADDLE_SPEED = 300-500 pixels/second
PADDLE_WIDTH = 60-100 pixels
PADDLE_HEIGHT = 10-15 pixels
BRICK_WIDTH = 50-75 pixels
BRICK_HEIGHT = 20-30 pixels
WALL_THICKNESS = 10 pixels
MAX_BOUNCE_ANGLE = 60-75 degrees
```