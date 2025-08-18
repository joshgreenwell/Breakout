# Developer Console Guide

The game includes a built-in developer console for testing and debugging. All commands use the numpad keys.

## Numpad Key Commands

### Powerup Spawning
- **Numpad 1**: Spawn Fire Coin (ball passes through bricks)
- **Numpad 2**: Spawn Frost Coin (next hit breaks any brick)
- **Numpad 3**: Spawn Speed Coin (increase ball speed)
- **Numpad 4**: Spawn Multi Ball (spawn extra ball)
- **Numpad 5**: Spawn Wide Paddle (50% wider paddle)
- **Numpad 6**: Spawn Paddle Speed (faster paddle movement)

### Level Control
- **Numpad 7**: Go to previous level
- **Numpad 8**: Go to next level
- **Numpad Enter**: Instantly win current level

### Life Management
- **Numpad 9**: Add one life
- **Numpad 0**: Remove one life

### Game State Manipulation
- **Numpad +**: Add 1000 points to score
- **Numpad -**: Clear all active powerups
- **Numpad ***: Kill all balls (triggers life lost)
- **Numpad /**: Destroy a random brick
- **Numpad .**: Toggle invincibility mode

## Visual Feedback

When a developer command is executed, you'll see:
- A green "[DEV]" message at the bottom center of the screen
- The message displays for 2 seconds
- Shows the action that was performed

## Help Text

At the bottom left of the screen during gameplay, you'll see a small help text reminder of the available commands.

## Usage Notes

- Commands only work during the **Playing** state
- Powerups spawn above the paddle and fall normally
- Level changes preserve your current score and lives
- Invincibility mode prevents ball loss but doesn't affect other game mechanics
- The console is always enabled in development builds

## Testing Scenarios

Use these commands to quickly test different game situations:

1. **Test powerup combinations**: Spawn multiple powerups with keys 1-6
2. **Test level progression**: Use key 8 to skip through levels
3. **Test game over**: Use key 0 repeatedly to trigger game over
4. **Test victory**: Use Enter key to instantly complete a level
5. **Test life system**: Use keys 9 and 0 to manipulate lives
6. **Test scoring**: Use + key to quickly increase score
7. **Test edge cases**: Use * to kill balls, / to destroy bricks randomly

## Debug Mode Indicator

The game shows "[DEV MODE]" text at the bottom left corner when the developer console is active, along with a summary of available commands.