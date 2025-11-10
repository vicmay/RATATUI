#!/usr/bin/env tclsh

# Canvas Plot Example - Demonstrates plotting mathematical functions
# This example shows how to plot sine and cosine functions using canvas

# Load the ratatui package
load ../target/release/libratatuitcl.so

# Initialize the terminal
ratatui::init

# Create a canvas with coordinate bounds for plotting
ratatui::canvas::create "plot" 0.0 6.28318530718 -1.5 1.5

# Draw axes
ratatui::canvas::line "plot" 0.0 0.0 6.28318530718 0.0 "white"
ratatui::canvas::line "plot" 0.0 -1.5 0.0 1.5 "white"

# Generate points for sine function
set sine_points [list]
set x 0.0
while {$x <= 6.28318530718} {
    set y [expr {sin($x)}]
    lappend sine_points [list $x $y]
    set x [expr {$x + 0.1}]
}

# Generate points for cosine function
set cosine_points [list]
set x 0.0
while {$x <= 6.28318530718} {
    set y [expr {cos($x)}]
    lappend cosine_points [list $x $y]
    set x [expr {$x + 0.1}]
}

# Draw sine function in red
ratatui::canvas::points "plot" $sine_points "red"

# Draw cosine function in blue
ratatui::canvas::points "plot" $cosine_points "blue"

# Draw grid lines
for {set i 1} {$i <= 6} {incr i} {
    set x [expr {$i * 1.0}]
    ratatui::canvas::line "plot" $x -1.5 $x 1.5 "darkgray"
}

for {set i -1} {$i <= 1} {incr i} {
    if {$i != 0} {
        set y [expr {$i * 1.0}]
        ratatui::canvas::line "plot" 0.0 $y 6.28318530718 $y "darkgray"
    }
}

# Render the canvas
ratatui::canvas::render "plot" "Function Plot: sin(x) in red, cos(x) in blue - Press 'q' to quit"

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
