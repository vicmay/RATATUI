#!/usr/bin/env tclsh
# Test stateful table widget

load ./libratatuitcl.so

ratatui::init

set data [list \
    [list "Alice" "Engineering" "95000"] \
    [list "Bob" "Marketing" "75000"] \
    [list "Carol" "Sales" "82000"] \
    [list "Dave" "Engineering" "98000"] \
]

ratatui::table::state::create "emp_table"

puts "Testing stateful table widget..."
puts "Selection should move through rows 0, 1, 2, 3"
puts ""

# Select each row
for {set i 0} {$i < 4} {incr i} {
    ratatui::table::state::select "emp_table" $i
    ratatui::table::stateful $data "emp_table" "Employee Table - Selected Row $i"
    after 1500
}

# Test with custom style
ratatui::style::create "highlight" "black" "green" "bold"

ratatui::table::state::select "emp_table" 1
ratatui::table::stateful $data "emp_table" "With Green Highlight - Row 1" "highlight"
after 2000

ratatui::cleanup

puts ""
puts "✓ Stateful table test complete!"
puts ""
puts "What you should have seen:"
puts "1. >> symbol moved through rows 0, 1, 2, 3"
puts "2. Final screen showed row 1 with green highlight"
puts ""
puts "If the >> symbol moved correctly, stateful tables work!"
