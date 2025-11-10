#!/usr/bin/env tclsh
# -*- coding: utf-8 -*-

# Interactive List Example - Use arrow keys to navigate, 'q' to quit
# This is a truly interactive example that responds to keyboard input

# Ensure proper UTF-8 encoding
fconfigure stdout -encoding utf-8
fconfigure stderr -encoding utf-8

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# Create a list state
ratatui::list::state::create "mylist"

# Create list items with emoji (now properly supported!)
set items [list \
    "🍎 Apple" \
    "🍌 Banana" \
    "🍒 Cherry" \
    "🥝 Kiwi" \
    "🫐 Blueberry" \
    "🍇 Grapes" \
    "🍊 Orange" \
]

# Create custom style for selection
ratatui::style::create "highlight" "black" "cyan" "bold"

# Start with first item selected
set selected 0
ratatui::list::state::select "mylist" $selected

# Main loop
set running 1
while {$running} {
    # Render the list
    ratatui::list::stateful $items "mylist" "Fruits - Use ↑↓ arrows, Enter to select, Q to quit" "highlight"
    
    # Poll for keyboard input (100ms timeout)
    set key [ratatui::poll_key 100]
    
    if {$key != ""} {
        switch $key {
            "Up" {
                # Move selection up
                if {$selected > 0} {
                    incr selected -1
                    ratatui::list::state::select "mylist" $selected
                }
            }
            "Down" {
                # Move selection down
                if {$selected < [expr {[llength $items] - 1}]} {
                    incr selected 1
                    ratatui::list::state::select "mylist" $selected
                }
            }
            "Enter" {
                # Show selected item in title
                set item [lindex $items $selected]
                ratatui::list::stateful $items "mylist" "You selected: $item (Press Q to quit)" "highlight"
                after 1500
            }
            "q" -
            "Q" -
            "Ctrl+c" {
                # Quit
                set running 0
            }
        }
    }
}

# Cleanup
ratatui::cleanup
