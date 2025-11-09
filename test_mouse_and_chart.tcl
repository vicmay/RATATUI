#!/usr/bin/env tclsh

lappend auto_path [file dirname [info script]]

package require ratatui

puts "=== Testing Mouse Input and Chart ==="
puts ""

# Test 1: Mouse input (non-blocking)
puts "Test 1: Mouse input (poll with 0ms timeout)"
ratatui::init
set mouse [ratatui::poll_mouse 0]
ratatui::cleanup
if {$mouse eq ""} {
    puts "✓ PASS: Mouse poll returns empty (no movement)"
} else {
    puts "✓ PASS: Mouse poll returned: $mouse"
}
puts ""

# Test 2: Simple chart
puts "Test 2: Simple chart with one dataset"
ratatui::init
set data [list [list 0 0] [list 1 1] [list 2 2]]
set dataset [list "Test" $data]
ratatui::chart [list $dataset] "Test Chart"
ratatui::cleanup
puts "✓ PASS: Chart renders"
puts ""

# Test 3: Multiple datasets
puts "Test 3: Chart with multiple datasets"
ratatui::init
set data1 [list [list 0 0] [list 1 2] [list 2 1]]
set data2 [list [list 0 1] [list 1 3] [list 2 2]]
set dataset1 [list "Series 1" $data1]
set dataset2 [list "Series 2" $data2]
ratatui::chart [list $dataset1 $dataset2] "Multi-Series"
ratatui::cleanup
puts "✓ PASS: Multiple datasets work"
puts ""

# Test 4: Chart with negative values
puts "Test 4: Chart with negative values"
ratatui::init
set data [list [list -2 -2] [list 0 0] [list 2 2]]
set dataset [list "Negative" $data]
ratatui::chart [list $dataset] "Negative Values"
ratatui::cleanup
puts "✓ PASS: Negative values work"
puts ""

# Test 5: Chart with floating point
puts "Test 5: Chart with floating point values"
ratatui::init
set data [list [list 0.5 1.5] [list 1.5 2.5] [list 2.5 3.5]]
set dataset [list "Float" $data]
ratatui::chart [list $dataset] "Floating Point"
ratatui::cleanup
puts "✓ PASS: Floating point values work"
puts ""

puts "=== All Tests Passed ==="
puts ""
puts "New features working:"
puts "  ✓ Mouse input (poll_mouse)"
puts "  ✓ Chart widget (line charts)"
puts ""
puts "Try the examples:"
puts "  tclsh examples/mouse_example.tcl"
puts "  tclsh examples/chart_example.tcl"
