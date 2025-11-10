#!/usr/bin/env tclsh

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# Create a list state
ratatui::list::state::create "mylist"

# Create list items
set items [list "Apple" "Banana" "Cherry" "Date" "Elderberry" "Fig" "Grape"]

# Display list with no selection
ratatui::list::stateful $items "mylist" "Fruits (No Selection)"
after 1000

# Select first item
ratatui::list::state::select "mylist" 0
ratatui::list::stateful $items "mylist" "Fruits (Selected: 0)"
after 1000

# Select third item
ratatui::list::state::select "mylist" 2
ratatui::list::stateful $items "mylist" "Fruits (Selected: 2)"
after 1000

# Select last item
ratatui::list::state::select "mylist" 6
ratatui::list::stateful $items "mylist" "Fruits (Selected: 6)"
after 1000

# Animated selection demo - forward
for {set i 0} {$i < [llength $items]} {incr i} {
    ratatui::list::state::select "mylist" $i
    ratatui::list::stateful $items "mylist" "Fruits - Animated Demo (Forward)"
    after 500
}

# Animated selection demo - reverse
for {set i [expr {[llength $items] - 1}]} {$i >= 0} {incr i -1} {
    ratatui::list::state::select "mylist" $i
    ratatui::list::stateful $items "mylist" "Fruits - Animated Demo (Reverse)"
    after 500
}

# Cleanup
ratatui::cleanup
