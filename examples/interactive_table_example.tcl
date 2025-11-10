#!/usr/bin/env tclsh
# -*- coding: utf-8 -*-

# Interactive Table Example - Use arrow keys to navigate, 'q' to quit
# This is a truly interactive example that responds to keyboard input

# Ensure proper UTF-8 encoding
fconfigure stdout -encoding utf-8
fconfigure stderr -encoding utf-8

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# Create a table state
ratatui::table::state::create "mytable"

# Create table data
set rows [list \
    [list "Alice" "25" "Engineer" "San Francisco"] \
    [list "Bob" "30" "Designer" "New York"] \
    [list "Charlie" "35" "Manager" "London"] \
    [list "Diana" "28" "Developer" "Tokyo"] \
    [list "Eve" "32" "Analyst" "Paris"] \
    [list "Frank" "29" "DevOps" "Berlin"] \
    [list "Grace" "31" "QA" "Sydney"] \
]

# Create custom styles
ratatui::style::create "selected" "black" "yellow" "bold"
ratatui::style::create "info" "cyan" "" "italic"

# Start with first row selected
set selected 0
ratatui::table::state::select "mytable" $selected

# Main loop
set running 1
while {$running} {
    # Get current row info
    set row [lindex $rows $selected]
    set name [lindex $row 0]
    set age [lindex $row 1]
    set role [lindex $row 2]
    set location [lindex $row 3]
    
    # Render the table with info
    set title "Employee Database - Selected: $name ($role) | Use ↑↓ arrows, Q to quit"
    ratatui::table::stateful $rows "mytable" $title "selected"
    
    # Poll for keyboard input (100ms timeout)
    set key [ratatui::poll_key 100]
    
    if {$key != ""} {
        switch $key {
            "Up" {
                # Move selection up
                if {$selected > 0} {
                    incr selected -1
                    ratatui::table::state::select "mytable" $selected
                }
            }
            "Down" {
                # Move selection down
                if {$selected < [expr {[llength $rows] - 1}]} {
                    incr selected 1
                    ratatui::table::state::select "mytable" $selected
                }
            }
            "Home" {
                # Jump to first row
                set selected 0
                ratatui::table::state::select "mytable" $selected
            }
            "End" {
                # Jump to last row
                set selected [expr {[llength $rows] - 1}]
                ratatui::table::state::select "mytable" $selected
            }
            "Enter" {
                # Show detailed info
                set detail "Name: $name | Age: $age | Role: $role | Location: $location"
                ratatui::table::stateful $rows "mytable" $detail "info"
                after 2000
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
