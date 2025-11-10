#!/usr/bin/env tclsh

# Canvas Animation Example - Demonstrates animated drawing on canvas
# This example shows a rotating line and bouncing circle

# Load the ratatui package
load ../target/release/libratatuitcl.so

# Initialize the terminal
ratatui::init

# Create a canvas with coordinate bounds
ratatui::canvas::create "anim" -20.0 20.0 -20.0 20.0

# Animation parameters
set angle 0.0
set circle_x 0.0
set circle_y 0.0
set dx 0.5
set dy 0.3

puts "Canvas Animation - Press 'q' to quit"

# Animation loop
while {1} {
    # Clear the canvas
    ratatui::canvas::clear "anim"
    
    # Draw coordinate axes
    ratatui::canvas::line "anim" -20.0 0.0 20.0 0.0 "gray"
    ratatui::canvas::line "anim" 0.0 -20.0 0.0 20.0 "gray"
    
    # Draw rotating line
    set x1 [expr {15.0 * cos($angle)}]
    set y1 [expr {15.0 * sin($angle)}]
    ratatui::canvas::line "anim" 0.0 0.0 $x1 $y1 "cyan"
    
    # Draw bouncing circle
    ratatui::canvas::circle "anim" $circle_x $circle_y 3.0 "yellow"
    
    # Draw a fixed rectangle border
    ratatui::canvas::rectangle "anim" -18.0 -18.0 36.0 36.0 "green"
    
    # Update animation parameters
    set angle [expr {$angle + 0.1}]
    if {$angle > 6.28318530718} {
        set angle 0.0
    }
    
    # Update circle position
    set circle_x [expr {$circle_x + $dx}]
    set circle_y [expr {$circle_y + $dy}]
    
    # Bounce off walls
    if {$circle_x > 15.0 || $circle_x < -15.0} {
        set dx [expr {-$dx}]
    }
    if {$circle_y > 15.0 || $circle_y < -15.0} {
        set dy [expr {-$dy}]
    }
    
    # Render the canvas
    ratatui::canvas::render "anim" "Animated Canvas - Press 'q' to quit"
    
    # Check for quit key
    set key [ratatui::poll_key 50]
    if {$key == "q"} {
        break
    }
}

# Cleanup
ratatui::cleanup
