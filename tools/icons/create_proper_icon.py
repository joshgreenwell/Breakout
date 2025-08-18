#!/usr/bin/env python3
"""
Create a proper multi-resolution ICO file for Windows
"""

from PIL import Image, ImageDraw, ImageFont
import os

def create_breakout_icon():
    """Create a simple but professional Breakout game icon"""
    
    # Define sizes for Windows ICO (must include these specific sizes)
    sizes = [16, 32, 48, 64, 128, 256]
    
    images = []
    
    for size in sizes:
        # Create a new image with transparent background
        img = Image.new('RGBA', (size, size), (0, 0, 0, 0))
        draw = ImageDraw.Draw(img)
        
        # Draw background gradient (blue to dark blue)
        for y in range(size):
            color_value = int(20 + (60 * (1 - y/size)))
            draw.rectangle([0, y, size, y+1], 
                          fill=(0, color_value, color_value + 40, 255))
        
        # Draw some colorful bricks at the top
        brick_height = max(2, size // 16)
        brick_width = size // 5
        colors = [
            (255, 100, 100),  # Red
            (255, 200, 100),  # Orange
            (255, 255, 100),  # Yellow
            (100, 255, 100),  # Green
            (100, 200, 255),  # Blue
        ]
        
        for row in range(min(3, size // 16)):
            for col in range(5):
                x = col * brick_width + 2
                y = row * (brick_height + 1) + 2
                if x + brick_width - 2 <= size and y + brick_height <= size // 3:
                    color = colors[col % len(colors)]
                    draw.rectangle([x, y, x + brick_width - 2, y + brick_height],
                                 fill=color + (255,))
        
        # Draw a paddle at the bottom
        paddle_width = max(size // 3, 10)
        paddle_height = max(2, size // 16)
        paddle_x = (size - paddle_width) // 2
        paddle_y = size - paddle_height - max(2, size // 16)
        draw.rectangle([paddle_x, paddle_y, paddle_x + paddle_width, paddle_y + paddle_height],
                      fill=(200, 200, 255, 255))
        
        # Draw a ball
        ball_size = max(2, size // 12)
        ball_x = size // 2
        ball_y = size // 2 + size // 8
        draw.ellipse([ball_x - ball_size, ball_y - ball_size,
                     ball_x + ball_size, ball_y + ball_size],
                    fill=(255, 255, 255, 255))
        
        # Add 'B' letter for larger sizes
        if size >= 64:
            try:
                # Try to use a basic font
                font_size = size // 3
                # Draw a simple 'B' using rectangles
                b_x = size // 2 - size // 6
                b_y = size // 2 - size // 6
                b_width = max(2, size // 16)
                
                # Vertical line of B
                draw.rectangle([b_x, b_y, b_x + b_width, b_y + font_size],
                             fill=(255, 255, 255, 200))
                
                # Top horizontal
                draw.rectangle([b_x, b_y, b_x + font_size // 2, b_y + b_width],
                             fill=(255, 255, 255, 200))
                
                # Middle horizontal
                draw.rectangle([b_x, b_y + font_size // 2 - b_width // 2,
                              b_x + font_size // 2, b_y + font_size // 2 + b_width // 2],
                             fill=(255, 255, 255, 200))
                
                # Bottom horizontal
                draw.rectangle([b_x, b_y + font_size - b_width, 
                              b_x + font_size // 2, b_y + font_size],
                             fill=(255, 255, 255, 200))
                
                # Right curves (simplified as rectangles)
                draw.rectangle([b_x + font_size // 2 - b_width, b_y,
                              b_x + font_size // 2, b_y + font_size // 2],
                             fill=(255, 255, 255, 200))
                draw.rectangle([b_x + font_size // 2 - b_width, b_y + font_size // 2,
                              b_x + font_size // 2, b_y + font_size],
                             fill=(255, 255, 255, 200))
            except:
                pass  # If font fails, icon still works without letter
        
        images.append(img)
    
    # Save as ICO with all sizes
    images[0].save('assets/icon/icon.ico', format='ICO', 
                   sizes=[(s, s) for s in sizes],
                   append_images=images[1:])
    
    # Also save as PNG for other uses
    images[-1].save('assets/icon/icon.png', format='PNG')
    
    print(f"Created icon.ico with sizes: {sizes}")
    print(f"File size: {os.path.getsize('assets/icon/icon.ico')} bytes")

if __name__ == "__main__":
    try:
        from PIL import Image, ImageDraw
        create_breakout_icon()
        print("Icon created successfully!")
    except ImportError:
        print("Installing Pillow...")
        import subprocess
        subprocess.run(["pip", "install", "Pillow"])
        from PIL import Image, ImageDraw
        create_breakout_icon()
        print("Icon created successfully!")