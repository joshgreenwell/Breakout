#!/usr/bin/env python3
"""
Create a proper Windows icon with all required resolutions
"""

import subprocess
import sys

# Install Pillow if not available
try:
    from PIL import Image, ImageDraw
except ImportError:
    print("Installing Pillow...")
    subprocess.run([sys.executable, "-m", "pip", "install", "Pillow", "-q"])
    from PIL import Image, ImageDraw

def create_icon_image(size):
    """Create a single icon image at the specified size"""
    img = Image.new('RGBA', (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    
    # Background - dark blue gradient
    for y in range(size):
        intensity = int(20 + (40 * (1 - y/size)))
        color = (0, intensity, intensity + 20, 255)
        draw.rectangle([0, y, size, y+1], fill=color)
    
    # Draw colorful bricks at top
    if size >= 32:
        brick_rows = 3 if size >= 64 else 2
        brick_cols = 5
        brick_height = max(3, size // 12)
        brick_width = (size - 4) // brick_cols
        
        colors = [
            (220, 50, 50, 255),   # Red
            (255, 150, 50, 255),  # Orange
            (255, 220, 50, 255),  # Yellow
            (50, 220, 50, 255),   # Green
            (50, 150, 255, 255),  # Blue
        ]
        
        for row in range(brick_rows):
            for col in range(brick_cols):
                color = colors[(row + col) % len(colors)]
                x1 = col * brick_width + 2
                y1 = row * (brick_height + 2) + 2
                x2 = x1 + brick_width - 2
                y2 = y1 + brick_height
                
                if x2 <= size - 2 and y2 <= size // 3:
                    # Draw brick with slight 3D effect
                    draw.rectangle([x1, y1, x2, y2], fill=color)
                    # Highlight
                    highlight = tuple(min(255, c + 50) for c in color[:3]) + (255,)
                    draw.line([x1, y1, x2-1, y1], fill=highlight, width=1)
                    draw.line([x1, y1, x1, y2-1], fill=highlight, width=1)
                    # Shadow
                    shadow = tuple(max(0, c - 50) for c in color[:3]) + (255,)
                    draw.line([x1+1, y2, x2, y2], fill=shadow, width=1)
                    draw.line([x2, y1+1, x2, y2], fill=shadow, width=1)
    
    # Draw paddle
    paddle_width = max(size // 3, 8)
    paddle_height = max(3, size // 10)
    paddle_x = (size - paddle_width) // 2
    paddle_y = size - paddle_height * 2
    
    # Paddle with gradient
    for i in range(paddle_height):
        intensity = 180 + (i * 40 // paddle_height)
        color = (intensity, intensity, 255, 255)
        draw.rectangle(
            [paddle_x, paddle_y + i, paddle_x + paddle_width, paddle_y + i + 1],
            fill=color
        )
    
    # Draw ball
    ball_radius = max(2, size // 10)
    ball_center_x = size // 2
    ball_center_y = size // 2
    
    # Ball with gradient effect
    for r in range(ball_radius, 0, -1):
        intensity = 255 - ((ball_radius - r) * 50 // ball_radius)
        color = (intensity, intensity, intensity, 255)
        draw.ellipse(
            [ball_center_x - r, ball_center_y - r,
             ball_center_x + r, ball_center_y + r],
            fill=color
        )
    
    # Add "B" letter for larger icons
    if size >= 128:
        # Draw stylized "B" using shapes
        b_size = size // 4
        b_x = size // 2 - b_size // 2
        b_y = size // 2 - b_size // 2
        b_thick = max(3, size // 20)
        
        # Make it semi-transparent white
        b_color = (255, 255, 255, 180)
        
        # Vertical bar
        draw.rectangle([b_x, b_y, b_x + b_thick, b_y + b_size], fill=b_color)
        
        # Top curve
        draw.rectangle([b_x, b_y, b_x + b_size//2, b_y + b_thick], fill=b_color)
        draw.rectangle([b_x + b_size//2 - b_thick, b_y, 
                       b_x + b_size//2, b_y + b_size//2], fill=b_color)
        
        # Middle bar
        draw.rectangle([b_x, b_y + b_size//2 - b_thick//2,
                       b_x + b_size//2, b_y + b_size//2 + b_thick//2], fill=b_color)
        
        # Bottom curve
        draw.rectangle([b_x + b_size//2 - b_thick, b_y + b_size//2,
                       b_x + b_size//2, b_y + b_size], fill=b_color)
        draw.rectangle([b_x, b_y + b_size - b_thick,
                       b_x + b_size//2, b_y + b_size], fill=b_color)
    
    return img

def create_windows_icon():
    """Create a proper Windows .ico file with all standard sizes"""
    
    # Windows requires these specific sizes for proper display everywhere
    # 16x16 - Small icon (file lists, title bar in some cases)
    # 32x32 - Standard icon size
    # 48x48 - Windows large icon
    # 256x256 - Windows Vista+ explorer
    
    # Only use sizes that ICO format properly supports
    sizes = [16, 32, 48, 256]
    images = []
    
    print("Creating icon images...")
    for size in sizes:
        img = create_icon_image(size)
        images.append(img)
        print(f"  - Created {size}x{size}")
    
    # Save as ICO with all sizes
    print("\nSaving as Windows ICO...")
    ico_path = "assets/icon/icon.ico"
    
    # Save the largest image first with all smaller sizes
    # This ensures Windows can find all the resolutions it needs
    images[-1].save(
        ico_path,
        format='ICO',
        append_images=images[:-1]
    )
    
    # Also save individual PNGs for other uses
    print("Saving individual PNGs...")
    for size, img in zip(sizes, images):
        png_path = f"assets/icon/icon_{size}x{size}.png"
        img.save(png_path, format='PNG')
    
    # Save the largest as the main PNG
    images[-1].save("assets/icon/icon.png", format='PNG')
    
    import os
    file_size = os.path.getsize(ico_path)
    print(f"\n[OK] Created {ico_path}")
    print(f"  File size: {file_size:,} bytes")
    print(f"  Resolutions: {', '.join(f'{s}x{s}' for s in sizes)}")
    
    if file_size < 5000:
        print("\n[WARNING] Icon file seems small. It might not contain all resolutions.")
    else:
        print("\n[OK] Icon file size looks good!")

if __name__ == "__main__":
    create_windows_icon()
    print("\nIcon created successfully!")
    print("\nNOTE: You must rebuild the executable for the icon to take effect:")
    print("  cargo clean")
    print("  cargo build --release")