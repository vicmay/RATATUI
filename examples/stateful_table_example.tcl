#!/usr/bin/env tclsh

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# Create a table state
ratatui::table::state::create "mytable"

# Create table data
set rows [list \
    [list "Alice" "25" "Engineer"] \
    [list "Bob" "30" "Designer"] \
    [list "Charlie" "35" "Manager"] \
    [list "Diana" "28" "Developer"] \
    [list "Eve" "32" "Analyst"] \
]

# Display table with no selection
ratatui::table::stateful $rows "mytable" "Employee Table (No Selection)"
after 1000

# Select first row
ratatui::table::state::select "mytable" 0
ratatui::table::stateful $rows "mytable" "Employee Table (Selected: Alice)"
after 1000

# Select second row
ratatui::table::state::select "mytable" 1
ratatui::table::stateful $rows "mytable" "Employee Table (Selected: Bob)"
after 1000

# Select third row
ratatui::table::state::select "mytable" 2
ratatui::table::stateful $rows "mytable" "Employee Table (Selected: Charlie)"
after 1000

# Select fourth row
ratatui::table::state::select "mytable" 3
ratatui::table::stateful $rows "mytable" "Employee Table (Selected: Diana)"
after 1000

# Select last row
ratatui::table::state::select "mytable" 4
ratatui::table::stateful $rows "mytable" "Employee Table (Selected: Eve)"
after 1000

# Animated selection demo - forward
for {set i 0} {$i < [llength $rows]} {incr i} {
    ratatui::table::state::select "mytable" $i
    set row [lindex $rows $i]
    set name [lindex $row 0]
    ratatui::table::stateful $rows "mytable" "Employee Table - Animated Demo (Forward)"
    after 500
}

# Animated selection demo - reverse
for {set i [expr {[llength $rows] - 1}]} {$i >= 0} {incr i -1} {
    ratatui::table::state::select "mytable" $i
    set row [lindex $rows $i]
    set name [lindex $row 0]
    ratatui::table::stateful $rows "mytable" "Employee Table - Animated Demo (Reverse)"
    after 500
}

# Cleanup
ratatui::cleanup
