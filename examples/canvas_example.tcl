#!/usr/bin/env tclsh

# Canvas Example - Demonstrates drawing shapes on a canvas
# This example shows how to use the canvas widget to draw lines, rectangles, circles, and points

# Load the ratatui package
load ../target/release/libratatuitcl.so

# Initialize the terminal
ratatui::init

# Create a canvas with coordinate bounds
# Arguments: canvas_id x_min x_max y_min y_max
ratatui::canvas::create "mycanvas" -10.0 10.0 -10.0 10.0

# Draw a red line from (-8, -8) to (8, 8)
ratatui::canvas::line "mycanvas" -8.0 -8.0 8.0 8.0 "red"

# Draw a blue line from (-8, 8) to (8, -8)
ratatui::canvas::line "mycanvas" -8.0 8.0 8.0 -8.0 "blue"

# Draw a green rectangle at (0, 0) with width 6 and height 4
ratatui::canvas::rectangle "mycanvas" -3.0 -2.0 6.0 4.0 "green"

# Draw a yellow circle at (0, 0) with radius 5
ratatui::canvas::circle "mycanvas" 0.0 0.0 5.0 "yellow"

# Draw some cyan points
set points [list \
    [list -7.0 0.0] \
    [list -6.0 1.0] \
    [list -5.0 0.0] \
    [list -6.0 -1.0] \
]
ratatui::canvas::points "mycanvas" $points "cyan"

# Draw some magenta points
set points2 [list \
    [list 7.0 0.0] \
    [list 6.0 1.0] \
    [list 5.0 0.0] \
    [list 6.0 -1.0] \
]
ratatui::canvas::points "mycanvas" $points2 "magenta"

# Render the canvas with a title
ratatui::canvas::render "mycanvas" "Canvas Demo - Press 'q' to quit"

# Wait for user input
puts "Press 'q' to quit..."
while {1} {
    set key [ratatui::poll_key 100]
    if {$key == "q"} {
        break
    }
}

# Cleanup
ratatui::cleanup
